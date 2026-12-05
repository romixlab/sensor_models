//! Models of an inertial measurement unit's gyroscope and accelerometer, one axis each.
//!
//! A [`Gyroscope`] reports the true angular velocity plus three errors:
//!
//! - A constant bias, drawn once from the sensor's noise stream when the model is made, uniformly within
//!   ±[`GyroConfig::bias_max`]. It stays the same for the whole run, as a gyroscope's turn-on bias does.
//! - White noise, configured as a noise density in (rad/s)/√Hz ([`RateNoiseDensity`]). A sample over the time step `dt` has the standard
//!   deviation density / √dt.
//! - Quantisation to the sensor's [`GyroConfig::resolution`].
//!
//! An [`Accelerometer`] reports the true acceleration with white noise and quantisation.
//!
//! A three-axis unit is three models of each kind, each with its own [`NoiseSource`] stream.
//!
//! ```
//! use exact_units::{Fixed, prefix::One, units};
//! use sensor_models_imu::{GyroConfig, Gyroscope, RateNoiseDensity};
//! use sensor_models_noise::{NoiseSource, StreamId};
//!
//! type AngularVelocity = Fixed<units::AngularVelocity, One, f32>;
//! let config = GyroConfig {
//!     bias_max: AngularVelocity::bounded(0.01),
//!     noise_density: RateNoiseDensity::bounded(0.000_07),
//!     resolution: Some(AngularVelocity::bounded(0.000_15)),
//! };
//! let mut yaw = Gyroscope::new(config, NoiseSource::new(42, StreamId::from_name("imu.gyro.z")))?;
//!
//! let dt = Fixed::<units::Second, One, f32>::bounded(0.001);
//! let reading = yaw.sample(AngularVelocity::bounded(1.0), dt);
//! assert!((reading.get() - 1.0).abs() < 0.02);
//! assert!(yaw.bias().get().abs() <= 0.01);
//! # Ok::<(), sensor_models_imu::ConfigError>(())
//! ```

#![no_std]

use core::fmt;

use exact_units::Fixed;
use exact_units::prefix::One;
use exact_units::units::{self, Hertz, Per, Second, Sqrt};
use sensor_models_noise::NoiseSource;

/// An angular velocity, in rad/s.
pub type AngularVelocity = Fixed<units::AngularVelocity, One, f32>;
/// An acceleration, in m/s².
pub type Acceleration = Fixed<units::Acceleration, One, f32>;
/// A time step, in seconds.
pub type Time = Fixed<Second, One, f32>;
/// A gyroscope's white noise density, in (rad/s)/√Hz.
pub type RateNoiseDensity = Fixed<Per<units::AngularVelocity, Sqrt<Hertz>>, One, f32>;
/// An accelerometer's white noise density, in (m/s²)/√Hz.
pub type AccelNoiseDensity = Fixed<Per<units::Acceleration, Sqrt<Hertz>>, One, f32>;

/// The configuration of a one-axis gyroscope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GyroConfig {
    /// The largest magnitude of the constant bias. The bias is drawn uniformly from `[-bias_max, bias_max]`.
    pub bias_max: AngularVelocity,
    /// The white noise density.
    pub noise_density: RateNoiseDensity,
    /// The step of the reported angular velocity, or `None` to report it unrounded.
    pub resolution: Option<AngularVelocity>,
}

/// The configuration of a one-axis accelerometer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccelConfig {
    /// The white noise density.
    pub noise_density: AccelNoiseDensity,
    /// The step of the reported acceleration, or `None` to report it unrounded.
    pub resolution: Option<Acceleration>,
}

/// Why a [`GyroConfig`] or an [`AccelConfig`] was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// A field is infinite; the field's name is given.
    NotFinite(&'static str),
    /// A field that cannot be negative is; the field's name is given.
    Negative(&'static str),
    /// `resolution` is zero or negative.
    ResolutionNotPositive,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFinite(field) => write!(f, "IMU config: {field} is not finite"),
            Self::Negative(field) => write!(f, "IMU config: {field} is negative"),
            Self::ResolutionNotPositive => f.write_str("IMU config: resolution is not above zero"),
        }
    }
}

impl core::error::Error for ConfigError {}

/// A one-axis gyroscope: a constant bias, white noise and quantisation.
#[derive(Debug, Clone, PartialEq)]
pub struct Gyroscope {
    config: GyroConfig,
    bias: AngularVelocity,
    channel: Channel,
}

impl Gyroscope {
    /// A gyroscope with `config`, drawing its bias and its noise from `noise`.
    ///
    /// The bias is the stream's first draw. `noise` belongs to this sensor alone: another channel sharing it would
    /// change this one's bias and readings.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] naming the first check `config` fails.
    ///
    /// # Panics
    ///
    /// Never: the bias is a draw within the finite `bias_max`, which is not NaN.
    pub fn new(config: GyroConfig, mut noise: NoiseSource) -> Result<Self, ConfigError> {
        let bias_max = config.bias_max.get();
        check_non_negative("bias_max", bias_max)?;
        let bias = AngularVelocity::try_new(noise.uniform_in(-bias_max, bias_max))
            .expect("a draw within finite bounds is not NaN");
        let channel = Channel::new(
            config.noise_density.get(),
            config.resolution.map(AngularVelocity::get),
            noise,
        )?;
        Ok(Self {
            config,
            bias,
            channel,
        })
    }

    /// The configuration.
    pub const fn config(&self) -> &GyroConfig {
        &self.config
    }

    /// The constant bias this gyroscope drew from its seed.
    pub const fn bias(&self) -> AngularVelocity {
        self.bias
    }

    /// One reading for the true angular velocity `truth`, averaged over the time step `dt`.
    ///
    /// # Panics
    ///
    /// Where `dt` is not above zero or not finite: a broken precondition of the simulator.
    pub fn sample(&mut self, truth: AngularVelocity, dt: Time) -> AngularVelocity {
        let measured = self.channel.sample(truth.get() + self.bias.get(), dt);
        AngularVelocity::try_new(measured)
            .expect("finite noise added to a NaN-free value is not NaN")
    }
}

/// A one-axis accelerometer: white noise and quantisation.
#[derive(Debug, Clone, PartialEq)]
pub struct Accelerometer {
    config: AccelConfig,
    channel: Channel,
}

impl Accelerometer {
    /// An accelerometer with `config`, drawing its noise from `noise`.
    ///
    /// `noise` belongs to this sensor alone: another channel sharing it would change this one's readings.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] naming the first check `config` fails.
    pub fn new(config: AccelConfig, noise: NoiseSource) -> Result<Self, ConfigError> {
        let channel = Channel::new(
            config.noise_density.get(),
            config.resolution.map(Acceleration::get),
            noise,
        )?;
        Ok(Self { config, channel })
    }

    /// The configuration.
    pub const fn config(&self) -> &AccelConfig {
        &self.config
    }

    /// One reading for the true acceleration `truth`, averaged over the time step `dt`.
    ///
    /// # Panics
    ///
    /// Where `dt` is not above zero or not finite: a broken precondition of the simulator.
    pub fn sample(&mut self, truth: Acceleration, dt: Time) -> Acceleration {
        let measured = self.channel.sample(truth.get(), dt);
        Acceleration::try_new(measured).expect("finite noise added to a NaN-free value is not NaN")
    }
}

/// White noise of a density and quantisation: what the gyroscope and the accelerometer share.
#[derive(Debug, Clone, PartialEq)]
struct Channel {
    noise_density: f32,
    resolution: Option<f32>,
    noise: NoiseSource,
}

impl Channel {
    /// A channel after checking `noise_density` and `resolution`.
    fn new(
        noise_density: f32,
        resolution: Option<f32>,
        noise: NoiseSource,
    ) -> Result<Self, ConfigError> {
        check_non_negative("noise_density", noise_density)?;
        if let Some(step) = resolution {
            if !step.is_finite() {
                return Err(ConfigError::NotFinite("resolution"));
            }
            if step <= 0.0 {
                return Err(ConfigError::ResolutionNotPositive);
            }
        }
        Ok(Self {
            noise_density,
            resolution,
            noise,
        })
    }

    /// `value` with white noise for the time step `dt`, quantised.
    fn sample(&mut self, value: f32, dt: Time) -> f32 {
        let dt_s = dt.get();
        assert!(
            dt_s.is_finite() && dt_s > 0.0,
            "IMU sample: dt must be finite and above zero, is {dt_s} s"
        );
        let sigma = self.noise_density / libm::sqrtf(dt_s);
        let noisy = self.noise.normal(value, sigma);
        match self.resolution {
            Some(step) => libm::roundf(noisy / step) * step,
            None => noisy,
        }
    }
}

/// `Ok` where `value` is finite and not negative; else the error naming `field`.
fn check_non_negative(field: &'static str, value: f32) -> Result<(), ConfigError> {
    if !value.is_finite() {
        Err(ConfigError::NotFinite(field))
    } else if value < 0.0 {
        Err(ConfigError::Negative(field))
    } else {
        Ok(())
    }
}
