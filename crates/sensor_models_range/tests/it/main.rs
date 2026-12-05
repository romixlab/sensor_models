//! The rangefinder: determinism, noise statistics, quantisation, range limits and config checks.

use sensor_models_noise::{NoiseSource, StreamId};
use sensor_models_range::{
    ConfigError, Growth, Length, NoReading, RangeConfig, RangeFinder, RangeReading, Time,
};
use sensor_models_testkit::Stats;

const SAMPLES: usize = 100_000;

fn m(value: f32) -> Length {
    Length::bounded(value)
}

fn dt() -> Time {
    Time::bounded(0.02)
}

fn config() -> RangeConfig {
    RangeConfig {
        range_min: m(0.01),
        range_max: m(1.5),
        sigma_base: m(0.002),
        sigma_per_distance: Growth::bounded(0.02),
        resolution: None,
    }
}

fn finder(config: RangeConfig, seed: u64) -> RangeFinder {
    RangeFinder::new(
        config,
        NoiseSource::new(seed, StreamId::from_name("range.front")),
    )
    .expect("the test configs are valid")
}

fn distances(finder: &mut RangeFinder, truth: f32, count: usize) -> Vec<f32> {
    (0..count)
        .map(|_| {
            finder
                .sample(m(truth), dt())
                .distance()
                .expect("the truth is well inside the range")
                .get()
        })
        .collect()
}

#[test]
fn the_same_seed_gives_the_same_readings() {
    let mut a = finder(config(), 5);
    let mut b = finder(config(), 5);
    for i in 0..1000 {
        let truth = m(0.05 + i as f32 * 0.001);
        assert_eq!(a.sample(truth, dt()), b.sample(truth, dt()));
    }
    let mut other_seed = finder(config(), 6);
    assert_ne!(
        distances(&mut finder(config(), 5), 0.5, 8),
        distances(&mut other_seed, 0.5, 8)
    );
}

#[test]
fn another_sensor_leaves_the_readings_as_they_were() {
    let alone = distances(&mut finder(config(), 9), 0.3, 100);

    let mut front = finder(config(), 9);
    let mut left = RangeFinder::new(
        config(),
        NoiseSource::new(9, StreamId::from_name("range.left")),
    )
    .expect("valid config");
    let with_left: Vec<f32> = (0..100)
        .map(|_| {
            left.sample(m(0.1), dt());
            front
                .sample(m(0.3), dt())
                .distance()
                .expect("in range")
                .get()
        })
        .collect();
    assert_eq!(alone, with_left);
}

#[test]
fn the_noise_is_unbiased_with_sigma_growing_with_distance() {
    let mut finder = finder(config(), 1);
    for truth in [0.1_f32, 0.5, 1.0] {
        let expected_sigma = 0.002 + 0.02 * f64::from(truth);
        assert!((finder.sigma_at(m(truth)).get() as f64 - expected_sigma).abs() < 1e-7);
        let stats = Stats::of(distances(&mut finder, truth, SAMPLES));
        let standard_error = expected_sigma / (SAMPLES as f64).sqrt();
        assert!(
            (stats.mean - f64::from(truth)).abs() < 5.0 * standard_error,
            "truth {truth}: {stats:?}"
        );
        assert!(
            (stats.sigma / expected_sigma - 1.0).abs() < 0.02,
            "truth {truth}: expected sigma {expected_sigma}, {stats:?}"
        );
    }
}

#[test]
fn readings_are_multiples_of_the_resolution() {
    let step = 0.005_f32;
    let mut finder = finder(
        RangeConfig {
            resolution: Some(m(step)),
            ..config()
        },
        2,
    );
    for value in distances(&mut finder, 0.4, 10_000) {
        let steps = value / step;
        assert!(
            (steps - steps.round()).abs() < 1e-3,
            "{value} is no multiple of {step}"
        );
    }
}

#[test]
fn without_noise_a_reading_is_the_truth_rounded_to_the_resolution() {
    let mut finder = finder(
        RangeConfig {
            sigma_base: m(0.0),
            sigma_per_distance: Growth::bounded(0.0),
            resolution: Some(m(0.01)),
            ..config()
        },
        3,
    );
    let read =
        |finder: &mut RangeFinder, truth| finder.sample(m(truth), dt()).distance().map(Length::get);
    assert_eq!(read(&mut finder, 0.123), Some(0.12));
    assert_eq!(read(&mut finder, 0.127), Some(0.13));
    assert_eq!(read(&mut finder, 1.5), Some(1.5));
}

#[test]
fn outside_the_range_there_is_no_reading() {
    let mut finder = finder(config(), 4);
    for _ in 0..1000 {
        assert_eq!(
            finder.sample(m(3.0), dt()),
            RangeReading::NoReading(NoReading::TooFar)
        );
        // at zero distance sigma is 2 mm: a reading is either too near or at least range_min
        match finder.sample(m(0.0), dt()) {
            RangeReading::Distance(d) => assert!(d.get() >= 0.01, "{d:?} below range_min"),
            RangeReading::NoReading(why) => assert_eq!(why, NoReading::TooNear),
        }
        assert_eq!(
            finder.sample(m(-1.0), dt()),
            RangeReading::NoReading(NoReading::TooNear)
        );
    }
    assert_eq!(
        finder.sample(m(f32::INFINITY), dt()),
        RangeReading::NoReading(NoReading::TooFar)
    );
}

#[test]
fn near_the_maximum_some_readings_fall_out_of_range() {
    let mut finder = finder(config(), 8);
    // at 1.5 m sigma is 32 mm: half the readings measure beyond the maximum
    let too_far = (0..10_000)
        .filter(|_| finder.sample(m(1.5), dt()) == RangeReading::NoReading(NoReading::TooFar))
        .count();
    assert!(
        (4_500..5_500).contains(&too_far),
        "{too_far} of 10000 too far"
    );
}

#[test]
fn invalid_configs_are_refused() {
    let refused = |config| RangeFinder::new(config, NoiseSource::new(0, StreamId::new(0))).err();
    assert_eq!(
        refused(RangeConfig {
            range_min: m(1.5),
            ..config()
        }),
        Some(ConfigError::RangeMinNotBelowMax)
    );
    assert_eq!(
        refused(RangeConfig {
            range_min: m(-0.1),
            ..config()
        }),
        Some(ConfigError::RangeMinNegative)
    );
    assert_eq!(
        refused(RangeConfig {
            range_max: m(f32::INFINITY),
            ..config()
        }),
        Some(ConfigError::NotFinite("range_max"))
    );
    assert_eq!(
        refused(RangeConfig {
            sigma_base: m(-0.001),
            ..config()
        }),
        Some(ConfigError::SigmaNegative("sigma_base"))
    );
    assert_eq!(
        refused(RangeConfig {
            sigma_per_distance: Growth::bounded(-0.1),
            ..config()
        }),
        Some(ConfigError::SigmaNegative("sigma_per_distance"))
    );
    assert_eq!(
        refused(RangeConfig {
            resolution: Some(m(0.0)),
            ..config()
        }),
        Some(ConfigError::ResolutionNotPositive)
    );
}
