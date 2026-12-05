//! Test helpers of the `sensor_models` crates: sample statistics.
//!
//! ```
//! use sensor_models_testkit::Stats;
//!
//! let stats = Stats::of([1.0, 2.0, 3.0]);
//! assert_eq!(stats.mean, 2.0);
//! assert_eq!(stats.sigma, 1.0);
//! ```

#![no_std]

/// The count, mean and sample standard deviation of a set of samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    /// How many samples there were.
    pub count: u64,
    /// The mean of the samples.
    pub mean: f64,
    /// The sample standard deviation (Bessel's correction), 0 for fewer than two samples.
    pub sigma: f64,
}

impl Stats {
    /// The statistics of `samples`, by Welford's algorithm in `f64`.
    pub fn of(samples: impl IntoIterator<Item = f32>) -> Self {
        let mut count = 0_u64;
        let mut mean = 0.0_f64;
        let mut squares = 0.0_f64;
        for sample in samples {
            let x = f64::from(sample);
            count += 1;
            let delta = x - mean;
            mean += delta / count as f64;
            squares += delta * (x - mean);
        }
        let sigma = if count > 1 {
            libm::sqrt(squares / (count - 1) as f64)
        } else {
            0.0
        };
        Self { count, mean, sigma }
    }
}
