//! The noise source: determinism, independent streams and the distributions of its draws.

use sensor_models_noise::{NoiseSource, StreamId};
use sensor_models_testkit::Stats;

const SAMPLES: usize = 200_000;

fn draws(source: &mut NoiseSource, count: usize) -> Vec<u32> {
    (0..count).map(|_| source.next_u32()).collect()
}

#[test]
fn the_same_seed_and_stream_give_the_same_draws() {
    let mut a = NoiseSource::new(1234, StreamId::new(5));
    let mut b = NoiseSource::new(1234, StreamId::new(5));
    for _ in 0..1000 {
        assert_eq!(a.next_u32(), b.next_u32());
        assert_eq!(a.uniform().to_bits(), b.uniform().to_bits());
        assert_eq!(a.standard_normal().to_bits(), b.standard_normal().to_bits());
    }
}

/// The first draws of seed 0, stream 0: a change to the generator or its seeding changes every recorded run.
#[test]
fn the_draws_of_seed_0_stream_0_stay_as_recorded() {
    let mut source = NoiseSource::new(0, StreamId::new(0));
    assert_eq!(
        draws(&mut source, 4),
        [2991164808, 1268443235, 1601055435, 3338596885]
    );
}

#[test]
fn another_seed_or_stream_gives_other_draws() {
    let base = draws(&mut NoiseSource::new(1, StreamId::new(0)), 16);
    assert_ne!(base, draws(&mut NoiseSource::new(2, StreamId::new(0)), 16));
    assert_ne!(base, draws(&mut NoiseSource::new(1, StreamId::new(1)), 16));
}

#[test]
fn a_streams_draws_do_not_depend_on_other_streams() {
    let mut alone = NoiseSource::new(99, StreamId::from_name("range.front"));
    let expected: Vec<f32> = (0..100).map(|_| alone.standard_normal()).collect();

    // a second sensor added and sampled between the first one's draws
    let mut front = NoiseSource::new(99, StreamId::from_name("range.front"));
    let mut added = NoiseSource::new(99, StreamId::from_name("range.left"));
    let interleaved: Vec<f32> = (0..100)
        .map(|_| {
            added.standard_normal();
            front.standard_normal()
        })
        .collect();
    assert_eq!(expected, interleaved);
}

#[test]
fn neighbouring_streams_are_uncorrelated() {
    let mut a = NoiseSource::new(3, StreamId::new(0));
    let mut b = NoiseSource::new(3, StreamId::new(1));
    let products = (0..SAMPLES).map(|_| a.standard_normal() * b.standard_normal());
    let stats = Stats::of(products);
    // the mean of a product of independent unit normals has a standard error of 1/sqrt(n)
    assert!(
        stats.mean.abs() < 5.0 / (SAMPLES as f64).sqrt(),
        "{stats:?}"
    );
}

#[test]
fn stream_names_hash_with_fnv_1a() {
    assert_eq!(StreamId::from_name("").get(), 0xcbf2_9ce4_8422_2325);
    assert_eq!(StreamId::from_name("a").get(), 0xaf63_dc4c_8601_ec8c);
    assert_ne!(
        StreamId::from_name("imu.gyro.x"),
        StreamId::from_name("imu.gyro.y")
    );
}

#[test]
fn uniform_draws_cover_the_unit_interval_evenly() {
    let mut source = NoiseSource::new(11, StreamId::new(0));
    let values: Vec<f32> = (0..SAMPLES).map(|_| source.uniform()).collect();
    assert!(values.iter().all(|v| (0.0..1.0).contains(v)));
    let stats = Stats::of(values);
    assert!((stats.mean - 0.5).abs() < 0.005, "{stats:?}");
    // the standard deviation of U(0, 1) is 1/sqrt(12)
    assert!(
        (stats.sigma - (1.0_f64 / 12.0).sqrt()).abs() < 0.005,
        "{stats:?}"
    );
}

#[test]
fn uniform_in_stays_within_its_bounds() {
    let mut source = NoiseSource::new(12, StreamId::new(0));
    let values: Vec<f32> = (0..SAMPLES)
        .map(|_| source.uniform_in(-0.25, 0.75))
        .collect();
    assert!(values.iter().all(|v| (-0.25..=0.75).contains(v)));
    let stats = Stats::of(values);
    assert!((stats.mean - 0.25).abs() < 0.005, "{stats:?}");
    assert_eq!(source.uniform_in(2.0, 2.0), 2.0);
}

#[test]
#[should_panic(expected = "low 1 is above high 0")]
fn uniform_in_refuses_reversed_bounds() {
    NoiseSource::new(0, StreamId::new(0)).uniform_in(1.0, 0.0);
}

#[test]
fn standard_normal_draws_have_mean_0_and_sigma_1() {
    let mut source = NoiseSource::new(13, StreamId::new(0));
    let stats = Stats::of((0..SAMPLES).map(|_| source.standard_normal()));
    assert!(stats.mean.abs() < 0.01, "{stats:?}");
    assert!((stats.sigma - 1.0).abs() < 0.01, "{stats:?}");
}

#[test]
fn normal_draws_have_their_mean_and_sigma() {
    let mut source = NoiseSource::new(14, StreamId::new(0));
    let stats = Stats::of((0..SAMPLES).map(|_| source.normal(3.0, 0.5)));
    assert!((stats.mean - 3.0).abs() < 0.005, "{stats:?}");
    assert!((stats.sigma - 0.5).abs() < 0.005, "{stats:?}");
    // about 68.3 % of the draws fall within one sigma of the mean
    let mut source = NoiseSource::new(15, StreamId::new(0));
    let within = (0..SAMPLES)
        .filter(|_| source.standard_normal().abs() < 1.0)
        .count();
    let share = within as f64 / SAMPLES as f64;
    assert!(
        (share - 0.6827).abs() < 0.005,
        "share within one sigma: {share}"
    );
}

#[test]
#[should_panic(expected = "sigma must be finite and not negative")]
fn normal_refuses_a_negative_sigma() {
    NoiseSource::new(0, StreamId::new(0)).normal(0.0, -1.0);
}
