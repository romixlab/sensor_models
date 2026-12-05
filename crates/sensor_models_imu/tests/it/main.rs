//! The gyroscope and the accelerometer: determinism, a constant bias, noise statistics, quantisation and config
//! checks.

use sensor_models_imu::{
    AccelConfig, AccelNoiseDensity, Acceleration, Accelerometer, AngularVelocity, ConfigError,
    GyroConfig, Gyroscope, RateNoiseDensity, Time,
};
use sensor_models_noise::{NoiseSource, StreamId};
use sensor_models_testkit::Stats;

const SAMPLES: usize = 100_000;

fn rate(value: f32) -> AngularVelocity {
    AngularVelocity::bounded(value)
}

fn accel(value: f32) -> Acceleration {
    Acceleration::bounded(value)
}

fn seconds(value: f32) -> Time {
    Time::bounded(value)
}

fn gyro_config() -> GyroConfig {
    GyroConfig {
        bias_max: rate(0.02),
        noise_density: RateNoiseDensity::bounded(0.001),
        resolution: None,
    }
}

fn gyro(config: GyroConfig, seed: u64) -> Gyroscope {
    Gyroscope::new(
        config,
        NoiseSource::new(seed, StreamId::from_name("imu.gyro.z")),
    )
    .expect("the test configs are valid")
}

fn accel_config() -> AccelConfig {
    AccelConfig {
        noise_density: AccelNoiseDensity::bounded(0.002),
        resolution: None,
    }
}

fn accelerometer(config: AccelConfig, seed: u64) -> Accelerometer {
    Accelerometer::new(
        config,
        NoiseSource::new(seed, StreamId::from_name("imu.accel.x")),
    )
    .expect("the test configs are valid")
}

#[test]
fn the_same_seed_gives_the_same_bias_and_readings() {
    let mut a = gyro(gyro_config(), 21);
    let mut b = gyro(gyro_config(), 21);
    assert_eq!(a.bias(), b.bias());
    for i in 0..1000 {
        let truth = rate(i as f32 * 0.01);
        assert_eq!(
            a.sample(truth, seconds(0.001)),
            b.sample(truth, seconds(0.001))
        );
    }
    let mut c = accelerometer(accel_config(), 21);
    let mut d = accelerometer(accel_config(), 21);
    for i in 0..1000 {
        let truth = accel(i as f32 * 0.01);
        assert_eq!(
            c.sample(truth, seconds(0.001)),
            d.sample(truth, seconds(0.001))
        );
    }
}

#[test]
fn the_bias_lies_within_bias_max_and_differs_by_seed() {
    let biases: Vec<f32> = (0..2000)
        .map(|seed| gyro(gyro_config(), seed).bias().get())
        .collect();
    assert!(biases.iter().all(|b| b.abs() <= 0.02));
    let stats = Stats::of(biases.iter().copied());
    // uniform on [-0.02, 0.02]: mean 0, sigma 0.02 / sqrt(3)
    assert!(stats.mean.abs() < 0.001, "{stats:?}");
    assert!(
        (stats.sigma - 0.02 / 3.0_f64.sqrt()).abs() < 0.001,
        "{stats:?}"
    );
}

#[test]
fn without_noise_the_bias_stays_constant_over_a_run() {
    let mut gyro = gyro(
        GyroConfig {
            noise_density: RateNoiseDensity::bounded(0.0),
            ..gyro_config()
        },
        22,
    );
    let bias = gyro.bias().get();
    assert_ne!(bias, 0.0);
    for i in 0..10_000 {
        let truth = (i as f32 * 0.001).sin();
        let reading = gyro.sample(rate(truth), seconds(0.001)).get();
        assert_eq!(reading, truth + bias, "sample {i}");
    }
    assert_eq!(gyro.bias().get(), bias);
}

#[test]
fn with_noise_the_readings_average_to_truth_plus_bias() {
    let mut gyro = gyro(gyro_config(), 23);
    let bias = f64::from(gyro.bias().get());
    // the first and the last part of a run see the same bias
    for _ in 0..2 {
        let stats = Stats::of((0..SAMPLES).map(|_| gyro.sample(rate(0.5), seconds(0.001)).get()));
        let sigma = 0.001 / 0.001_f64.sqrt();
        assert!(
            (stats.mean - (0.5 + bias)).abs() < 5.0 * sigma / (SAMPLES as f64).sqrt(),
            "bias {bias}: {stats:?}"
        );
    }
}

#[test]
fn the_noise_sigma_is_the_density_over_the_root_of_dt() {
    for dt in [0.001_f32, 0.01, 0.1] {
        let expected = 0.001 / f64::from(dt).sqrt();
        let mut gyro = gyro(gyro_config(), 24);
        let stats = Stats::of((0..SAMPLES).map(|_| gyro.sample(rate(0.0), seconds(dt)).get()));
        assert!(
            (stats.sigma / expected - 1.0).abs() < 0.02,
            "dt {dt}: {stats:?}"
        );

        let expected = 0.002 / f64::from(dt).sqrt();
        let mut accelerometer = accelerometer(accel_config(), 24);
        let stats =
            Stats::of((0..SAMPLES).map(|_| accelerometer.sample(accel(9.81), seconds(dt)).get()));
        assert!(
            (stats.sigma / expected - 1.0).abs() < 0.02,
            "dt {dt}: {stats:?}"
        );
        let standard_error = expected / (SAMPLES as f64).sqrt();
        assert!(
            (stats.mean - 9.81).abs() < 5.0 * standard_error,
            "dt {dt}: {stats:?}"
        );
    }
}

#[test]
fn readings_are_multiples_of_the_resolution() {
    let gyro_step = 0.000_5_f32;
    let mut gyro = gyro(
        GyroConfig {
            resolution: Some(rate(gyro_step)),
            ..gyro_config()
        },
        25,
    );
    let accel_step = 0.01_f32;
    let mut accelerometer = accelerometer(
        AccelConfig {
            resolution: Some(accel(accel_step)),
            ..accel_config()
        },
        25,
    );
    for i in 0..10_000 {
        let truth = i as f32 * 0.000_37;
        let steps = gyro.sample(rate(truth), seconds(0.001)).get() / gyro_step;
        assert!((steps - steps.round()).abs() < 1e-3, "gyro: {steps} steps");
        let steps = accelerometer.sample(accel(truth), seconds(0.001)).get() / accel_step;
        assert!(
            (steps - steps.round()).abs() < 1e-3,
            "accelerometer: {steps} steps"
        );
    }
}

#[test]
fn another_axis_leaves_the_readings_as_they_were() {
    let mut alone = gyro(gyro_config(), 26);
    let expected: Vec<AngularVelocity> = (0..100)
        .map(|_| alone.sample(rate(0.1), seconds(0.001)))
        .collect();

    let mut z = gyro(gyro_config(), 26);
    let mut x = Gyroscope::new(
        gyro_config(),
        NoiseSource::new(26, StreamId::from_name("imu.gyro.x")),
    )
    .expect("valid config");
    assert_ne!(x.bias(), z.bias());
    let with_x: Vec<AngularVelocity> = (0..100)
        .map(|_| {
            x.sample(rate(0.3), seconds(0.001));
            z.sample(rate(0.1), seconds(0.001))
        })
        .collect();
    assert_eq!(expected, with_x);
}

#[test]
fn invalid_configs_are_refused() {
    let gyro_refused = |config| Gyroscope::new(config, NoiseSource::new(0, StreamId::new(0))).err();
    assert_eq!(
        gyro_refused(GyroConfig {
            bias_max: rate(-0.1),
            ..gyro_config()
        }),
        Some(ConfigError::Negative("bias_max"))
    );
    assert_eq!(
        gyro_refused(GyroConfig {
            noise_density: RateNoiseDensity::bounded(f32::INFINITY),
            ..gyro_config()
        }),
        Some(ConfigError::NotFinite("noise_density"))
    );
    assert_eq!(
        gyro_refused(GyroConfig {
            resolution: Some(rate(0.0)),
            ..gyro_config()
        }),
        Some(ConfigError::ResolutionNotPositive)
    );
    let accel_refused =
        |config| Accelerometer::new(config, NoiseSource::new(0, StreamId::new(0))).err();
    assert_eq!(
        accel_refused(AccelConfig {
            noise_density: AccelNoiseDensity::bounded(-1.0),
            ..accel_config()
        }),
        Some(ConfigError::Negative("noise_density"))
    );
    assert_eq!(
        accel_refused(AccelConfig {
            resolution: Some(accel(f32::INFINITY)),
            ..accel_config()
        }),
        Some(ConfigError::NotFinite("resolution"))
    );
}

#[test]
#[should_panic(expected = "dt must be finite and above zero")]
fn a_time_step_of_zero_is_refused() {
    gyro(gyro_config(), 0).sample(rate(0.0), seconds(0.0));
}
