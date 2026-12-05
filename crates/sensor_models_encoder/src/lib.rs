//! A wheel encoder model: the count an incremental encoder reports for a true wheel angle.
//!
//! The simulator integrates each wheel's angle, unwrapped over many turns. A [`WheelEncoder`] turns it into the
//! count a quadrature encoder and its counter report: the angle in whole steps of one turn over
//! [`EncoderConfig::counts_per_turn`], rounded down. The count changes exactly where the wheel crosses an edge, in
//! either direction.
//!
//! A simulator that tracks a wheel's travel rather than its angle divides the travel by the wheel's radius first.
//!
//! ```
//! use core::num::NonZeroU32;
//! use exact_units::{Fixed, prefix::One, units::{Radian, Second}};
//! use sensor_models_encoder::{EncoderConfig, WheelEncoder};
//!
//! let counts_per_turn = NonZeroU32::new(4096).expect("not zero");
//! let mut left = WheelEncoder::new(EncoderConfig { counts_per_turn });
//!
//! let half_turn = Fixed::<Radian, One, f32>::bounded(core::f32::consts::PI + 0.001);
//! let dt = Fixed::<Second, One, f32>::bounded(0.001);
//! let reading = left.sample(half_turn, dt);
//! assert_eq!(reading.count, 2048);
//! assert_eq!(reading.delta, 2048);
//! ```

#![no_std]

use core::f64::consts::TAU;
use core::num::NonZeroU32;

use exact_units::Fixed;
use exact_units::prefix::One;
use exact_units::units::{Radian, Second};

/// An angle, in radians.
pub type Angle = Fixed<Radian, One, f32>;
/// A time step, in seconds.
pub type Time = Fixed<Second, One, f32>;

/// The configuration of a wheel encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EncoderConfig {
    /// Counts per turn of the wheel, after quadrature decoding and any gearbox between motor and wheel.
    pub counts_per_turn: NonZeroU32,
}

/// What a wheel encoder reports for one sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EncoderReading {
    /// The count since the encoder started at angle zero; negative after turning backwards.
    pub count: i64,
    /// The change of the count since the previous sample, or since the start for the first sample.
    pub delta: i64,
}

/// A wheel encoder: an [`EncoderConfig`] and the count of its previous sample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WheelEncoder {
    config: EncoderConfig,
    previous_count: i64,
}

impl WheelEncoder {
    /// An encoder with `config`, at count zero.
    pub const fn new(config: EncoderConfig) -> Self {
        Self {
            config,
            previous_count: 0,
        }
    }

    /// The configuration.
    pub const fn config(&self) -> &EncoderConfig {
        &self.config
    }

    /// One reading for the wheel's true, unwrapped angle `truth`.
    ///
    /// This model's reading does not depend on the time step `_dt`; the parameter keeps the signature of every
    /// model in this repository alike.
    ///
    /// # Panics
    ///
    /// Where `truth` is infinite: a broken precondition of the simulator.
    pub fn sample(&mut self, truth: Angle, _dt: Time) -> EncoderReading {
        let angle_rad = truth.get();
        assert!(
            angle_rad.is_finite(),
            "WheelEncoder::sample: the wheel angle must be finite, is {angle_rad}"
        );
        let turns = f64::from(angle_rad) / TAU;
        let count = libm::floor(turns * f64::from(self.config.counts_per_turn.get())) as i64;
        let delta = count - self.previous_count;
        self.previous_count = count;
        EncoderReading { count, delta }
    }

    /// The wheel angle at which the count `count` begins: the lower edge of its step.
    ///
    /// # Panics
    ///
    /// Never: a quotient of finite numbers by a count that is not zero is not NaN.
    pub fn angle_of(&self, count: i64) -> Angle {
        let turns = count as f64 / f64::from(self.config.counts_per_turn.get());
        Angle::try_new((turns * TAU) as f32)
            .expect("a finite count over a count that is not zero is not NaN")
    }
}
