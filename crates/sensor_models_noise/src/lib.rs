//! Seeded, deterministic noise for sensor models.
//!
//! A [`NoiseSource`] is a small pseudo-random generator (PCG32, XSH-RR) for one sensor channel. It starts from two
//! numbers: the run's seed and the channel's [`StreamId`]. The same seed and stream give the same draws on every run
//! and every target, because the Gaussian draws go through `libm` rather than the platform's maths library.
//!
//! Each channel owns its source, so a channel's draws never depend on how many other channels exist or in which order
//! they are sampled. Adding a sensor to a robot leaves the noise of every other sensor as it was.
//!
//! ```
//! use sensor_models_noise::{NoiseSource, StreamId};
//!
//! let seed = 7;
//! let mut front = NoiseSource::new(seed, StreamId::from_name("range.front"));
//! let mut again = NoiseSource::new(seed, StreamId::from_name("range.front"));
//! assert_eq!(front.standard_normal(), again.standard_normal());
//!
//! let mut left = NoiseSource::new(seed, StreamId::from_name("range.left"));
//! assert_ne!(front.next_u32(), left.next_u32());
//! ```

#![no_std]

use core::f64::consts::TAU;

/// The identity of one noise stream: one per sensor channel of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StreamId(u64);

impl StreamId {
    /// The stream with the number `id`.
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// The stream named `name`, such as `"imu.gyro.z"`: the 64-bit FNV-1a hash of its UTF-8 bytes.
    ///
    /// The hash is fixed, so a name gives the same stream in every build.
    pub const fn from_name(name: &str) -> Self {
        const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0000_0100_0000_01b3;
        let mut hash = OFFSET_BASIS;
        let mut rest = name.as_bytes();
        while let [byte, tail @ ..] = rest {
            hash = (hash ^ *byte as u64).wrapping_mul(PRIME);
            rest = tail;
        }
        Self(hash)
    }

    /// The stream's number.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A deterministic source of uniform and Gaussian draws for one sensor channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoiseSource {
    pcg: Pcg32,
}

impl NoiseSource {
    /// The source of `stream` in the run seeded with `seed`.
    ///
    /// Both numbers pass through `SplitMix64` first, so neighbouring seeds or stream numbers give unrelated sequences.
    pub const fn new(seed: u64, stream: StreamId) -> Self {
        Self {
            pcg: Pcg32::new(splitmix64(seed), splitmix64(stream.0)),
        }
    }

    /// The next 32 uniformly distributed bits.
    pub const fn next_u32(&mut self) -> u32 {
        self.pcg.next_u32()
    }

    /// A uniform draw from `[0, 1)`, with 24 bits of resolution.
    pub const fn uniform(&mut self) -> f32 {
        const SCALE: f32 = 1.0 / (1u32 << 24) as f32;
        (self.next_u32() >> 8) as f32 * SCALE
    }

    /// A uniform draw from `[low, high]`.
    ///
    /// # Panics
    ///
    /// Where `low` or `high` is not finite, or `low > high`: a broken precondition of the caller.
    pub fn uniform_in(&mut self, low: f32, high: f32) -> f32 {
        assert!(low.is_finite(), "uniform_in: low must be finite, is {low}");
        assert!(
            high.is_finite(),
            "uniform_in: high must be finite, is {high}"
        );
        assert!(low <= high, "uniform_in: low {low} is above high {high}");
        low + (high - low) * self.uniform()
    }

    /// A draw from the standard normal distribution: mean 0, standard deviation 1.
    ///
    /// Box-Muller in `f64` from two 53-bit uniform draws, with `libm`'s `log` and `cos`. Each call uses four
    /// 32-bit draws and keeps no second value, so the stream's position depends only on the number of calls.
    pub fn standard_normal(&mut self) -> f32 {
        // (0, 1]: the logarithm of 0 is not a number
        let u1 = 1.0 - self.uniform_f64();
        let u2 = self.uniform_f64();
        let radius = libm::sqrt(-2.0 * libm::log(u1));
        (radius * libm::cos(TAU * u2)) as f32
    }

    /// A draw from the normal distribution with `mean` and standard deviation `sigma`.
    ///
    /// # Panics
    ///
    /// Where `sigma` is negative or not finite: a broken precondition of the caller.
    pub fn normal(&mut self, mean: f32, sigma: f32) -> f32 {
        assert!(
            sigma.is_finite() && sigma >= 0.0,
            "normal: sigma must be finite and not negative, is {sigma}"
        );
        mean + sigma * self.standard_normal()
    }

    /// A uniform draw from `[0, 1)` with 53 bits of resolution.
    fn uniform_f64(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / (1u64 << 53) as f64;
        let bits = ((self.next_u32() as u64) << 32) | self.next_u32() as u64;
        (bits >> 11) as f64 * SCALE
    }
}

/// PCG32 (XSH-RR): 64 bits of LCG state, 32-bit output, a stream chosen by the odd increment.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pcg32 {
    state: u64,
    increment: u64,
}

impl Pcg32 {
    const MULTIPLIER: u64 = 6_364_136_223_846_793_005;

    /// The generator of the reference `pcg32_srandom(initstate, initseq)`.
    const fn new(initstate: u64, initseq: u64) -> Self {
        let mut pcg = Self {
            state: 0,
            increment: (initseq << 1) | 1,
        };
        pcg.step();
        pcg.state = pcg.state.wrapping_add(initstate);
        pcg.step();
        pcg
    }

    const fn step(&mut self) {
        self.state = self
            .state
            .wrapping_mul(Self::MULTIPLIER)
            .wrapping_add(self.increment);
    }

    const fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.step();
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rotation = (old >> 59) as u32;
        xorshifted.rotate_right(rotation)
    }
}

/// `SplitMix64`'s finaliser: a bijection of `u64` that spreads neighbouring inputs over the whole range.
const fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::Pcg32;

    /// The first outputs of the PCG reference implementation's `pcg32-demo` (`pcg32_srandom(42, 54)`).
    #[test]
    fn pcg32_matches_the_reference_implementation() {
        let mut pcg = Pcg32::new(42, 54);
        let expected = [
            0xa15c02b7_u32,
            0x7b47f409,
            0xba1d3330,
            0x83d2f293,
            0xbfa4784b,
            0xcbed606e,
        ];
        for value in expected {
            assert_eq!(pcg.next_u32(), value);
        }
    }
}
