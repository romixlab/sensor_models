//! A rangefinder model: the distance a time-of-flight or infrared sensor reports for a true distance.
//!
//! The simulator measures the true distance along the sensor's axis, for example with a raycast. A [`RangeFinder`]
//! turns it into a reading in three steps:
//!
//! 1. It adds Gaussian noise whose standard deviation grows with distance: σ = a + b·d, where `a` is
//!    [`RangeConfig::sigma_base`] and `b` is [`RangeConfig::sigma_per_distance`].
//! 2. It rounds the noisy distance to the sensor's [`RangeConfig::resolution`].
//! 3. It reports the result only within [`RangeConfig::range_min`] and [`RangeConfig::range_max`]. Outside them the
//!    reading is [`RangeReading::NoReading`], which says on which side the limit was crossed.
//!
//! The limits apply to the noisy, rounded distance, as a real sensor judges its own measurement. A wall just inside
//! the maximum range therefore reads as out of range now and then.
//!
//! ```
//! use exact_units::{Fixed, prefix::One, units::{Meter, Ratio, Second}};
//! use sensor_models_noise::{NoiseSource, StreamId};
//! use sensor_models_range::{RangeConfig, RangeFinder, RangeReading};
//!
//! let metres = |m: f32| Fixed::<Meter, One, f32>::bounded(m);
//! let config = RangeConfig {
//!     range_min: metres(0.01),
//!     range_max: metres(1.5),
//!     sigma_base: metres(0.001),
//!     sigma_per_distance: Fixed::<Ratio, One, f32>::bounded(0.01),
//!     resolution: Some(metres(0.001)),
//! };
//! let noise = NoiseSource::new(42, StreamId::from_name("range.front"));
//! let mut front = RangeFinder::new(config, noise)?;
//!
//! let dt = Fixed::<Second, One, f32>::bounded(0.02);
//! match front.sample(metres(0.18), dt) {
//!     RangeReading::Distance(d) => assert!((d.get() - 0.18).abs() < 0.02),
//!     RangeReading::NoReading(why) => panic!("a wall at 18 cm is in range: {why:?}"),
//! }
//! # Ok::<(), sensor_models_range::ConfigError>(())
//! ```

#![no_std]

use core::fmt;

use exact_units::Fixed;
use exact_units::prefix::One;
use exact_units::units::{Meter, Ratio, Second};
use sensor_models_noise::NoiseSource;

/// A distance, in metres.
pub type Length = Fixed<Meter, One, f32>;
/// A dimensionless ratio: metres of standard deviation per metre of distance.
pub type Growth = Fixed<Ratio, One, f32>;
/// A time step, in seconds.
pub type Time = Fixed<Second, One, f32>;

/// The configuration of a rangefinder.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeConfig {
    /// The shortest distance the sensor reports; nearer gives [`NoReading::TooNear`].
    pub range_min: Length,
    /// The longest distance the sensor reports; farther gives [`NoReading::TooFar`].
    pub range_max: Length,
    /// The noise's standard deviation at zero distance: `a` in σ = a + b·d.
    pub sigma_base: Length,
    /// How much the standard deviation grows per metre of distance: `b` in σ = a + b·d.
    pub sigma_per_distance: Growth,
    /// The step of the reported distance, or `None` to report the noisy distance as it is.
    pub resolution: Option<Length>,
}

/// Why a [`RangeConfig`] was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// A field is infinite; the field's name is given.
    NotFinite(&'static str),
    /// `range_min` is negative.
    RangeMinNegative,
    /// `range_min` is not below `range_max`.
    RangeMinNotBelowMax,
    /// `sigma_base` or `sigma_per_distance` is negative; the field's name is given.
    SigmaNegative(&'static str),
    /// `resolution` is zero or negative.
    ResolutionNotPositive,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFinite(field) => write!(f, "range config: {field} is not finite"),
            Self::RangeMinNegative => f.write_str("range config: range_min is negative"),
            Self::RangeMinNotBelowMax => {
                f.write_str("range config: range_min is not below range_max")
            }
            Self::SigmaNegative(field) => write!(f, "range config: {field} is negative"),
            Self::ResolutionNotPositive => {
                f.write_str("range config: resolution is not above zero")
            }
        }
    }
}

impl core::error::Error for ConfigError {}

/// What a rangefinder reports for one sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RangeReading {
    /// A distance within the sensor's range.
    Distance(Length),
    /// No distance: the measurement fell outside the sensor's range.
    NoReading(NoReading),
}

impl RangeReading {
    /// The distance, or `None` where the sensor gave no reading.
    pub const fn distance(self) -> Option<Length> {
        match self {
            Self::Distance(d) => Some(d),
            Self::NoReading(_) => None,
        }
    }
}

/// Why a rangefinder gave no distance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoReading {
    /// The measured distance was below `range_min`.
    TooNear,
    /// The measured distance was above `range_max`, or the true distance was infinite: nothing in sight.
    TooFar,
}

/// A rangefinder: a [`RangeConfig`] and the noise stream of its channel.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeFinder {
    config: RangeConfig,
    noise: NoiseSource,
}

impl RangeFinder {
    /// A rangefinder with `config`, drawing its noise from `noise`.
    ///
    /// `noise` belongs to this sensor alone: another channel sharing it would change this one's readings.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] naming the first check `config` fails.
    pub fn new(config: RangeConfig, noise: NoiseSource) -> Result<Self, ConfigError> {
        let finite = [
            ("range_min", config.range_min.get()),
            ("range_max", config.range_max.get()),
            ("sigma_base", config.sigma_base.get()),
            ("sigma_per_distance", config.sigma_per_distance.get()),
            ("resolution", config.resolution.map_or(1.0, Length::get)),
        ];
        if let Some((field, _)) = finite.iter().find(|(_, value)| !value.is_finite()) {
            return Err(ConfigError::NotFinite(field));
        }
        if config.range_min.get() < 0.0 {
            return Err(ConfigError::RangeMinNegative);
        }
        if config.range_min.get() >= config.range_max.get() {
            return Err(ConfigError::RangeMinNotBelowMax);
        }
        if config.sigma_base.get() < 0.0 {
            return Err(ConfigError::SigmaNegative("sigma_base"));
        }
        if config.sigma_per_distance.get() < 0.0 {
            return Err(ConfigError::SigmaNegative("sigma_per_distance"));
        }
        if config.resolution.is_some_and(|step| step.get() <= 0.0) {
            return Err(ConfigError::ResolutionNotPositive);
        }
        Ok(Self { config, noise })
    }

    /// The configuration.
    pub const fn config(&self) -> &RangeConfig {
        &self.config
    }

    /// The standard deviation of the noise at the true distance `distance`: σ = a + b·d.
    ///
    /// # Panics
    ///
    /// Never: σ is a sum of products of NaN-free numbers, and a negative distance counts as zero.
    pub fn sigma_at(&self, distance: Length) -> Length {
        let sigma = self.sigma_m(distance.get());
        Length::try_new(sigma).expect("a sum of finite products of NaN-free numbers is not NaN")
    }

    /// One reading for the true distance `truth`.
    ///
    /// This model's reading does not depend on the time step `_dt`; the parameter keeps the signature of every
    /// model in this repository alike. An infinite `truth`, such as a ray that hits nothing, reads as
    /// [`NoReading::TooFar`] without a draw from the noise stream.
    ///
    /// # Panics
    ///
    /// Never: a distance is made only from a measurement within the finite range limits, which is not NaN.
    pub fn sample(&mut self, truth: Length, _dt: Time) -> RangeReading {
        let truth_m = truth.get();
        if truth_m.is_infinite() {
            let side = if truth_m > 0.0 {
                NoReading::TooFar
            } else {
                NoReading::TooNear
            };
            return RangeReading::NoReading(side);
        }
        let sigma = self.sigma_m(truth_m);
        if !sigma.is_finite() {
            // noise so large it overflows f32 leaves no finite measurement
            return RangeReading::NoReading(NoReading::TooFar);
        }
        let noisy = self.noise.normal(truth_m, sigma);
        let measured = match self.config.resolution {
            Some(step) => quantise(noisy, step.get()),
            None => noisy,
        };
        if measured < self.config.range_min.get() {
            RangeReading::NoReading(NoReading::TooNear)
        } else if measured > self.config.range_max.get() {
            RangeReading::NoReading(NoReading::TooFar)
        } else {
            let distance = Length::try_new(measured)
                .expect("a measurement within the finite range limits is not NaN");
            RangeReading::Distance(distance)
        }
    }

    /// σ = a + b·d in metres, never negative: a negative true distance counts as zero.
    fn sigma_m(&self, distance_m: f32) -> f32 {
        let growth = self.config.sigma_per_distance.get() * distance_m.max(0.0);
        self.config.sigma_base.get() + growth
    }
}

/// `value` rounded to the nearest multiple of `step`, halves away from zero.
fn quantise(value: f32, step: f32) -> f32 {
    libm::roundf(value / step) * step
}
