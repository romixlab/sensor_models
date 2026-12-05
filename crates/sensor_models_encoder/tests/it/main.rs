//! The wheel encoder: counts from angles, their sign, deltas and the angle of a count.

use core::f32::consts::TAU;
use core::num::NonZeroU32;

use sensor_models_encoder::{Angle, EncoderConfig, EncoderReading, Time, WheelEncoder};

fn encoder(counts_per_turn: u32) -> WheelEncoder {
    WheelEncoder::new(EncoderConfig {
        counts_per_turn: NonZeroU32::new(counts_per_turn).expect("the tests use counts above zero"),
    })
}

fn rad(value: f32) -> Angle {
    Angle::bounded(value)
}

fn dt() -> Time {
    Time::bounded(0.001)
}

/// The angle in the middle of step `count`, away from both edges.
fn mid_step(count: i64, counts_per_turn: u32) -> Angle {
    rad((count as f32 + 0.5) * TAU / counts_per_turn as f32)
}

#[test]
fn the_count_is_the_angle_in_whole_steps_rounded_down() {
    let mut encoder = encoder(1024);
    for count in [0_i64, 1, 7, 511, 1023, 1024, 10_000, -1, -2, -1025] {
        assert_eq!(encoder.sample(mid_step(count, 1024), dt()).count, count);
    }
}

#[test]
fn a_full_turn_is_counts_per_turn() {
    let mut encoder = encoder(360);
    let reading = encoder.sample(rad(3.0 * TAU + 0.001), dt());
    assert_eq!(reading.count, 3 * 360);
}

#[test]
fn delta_is_the_change_since_the_previous_sample() {
    let mut encoder = encoder(100);
    let counts = [5_i64, 5, 12, 3, -4, -4, 20];
    let mut previous = 0;
    for count in counts {
        let reading = encoder.sample(mid_step(count, 100), dt());
        assert_eq!(
            reading,
            EncoderReading {
                count,
                delta: count - previous
            }
        );
        previous = count;
    }
}

#[test]
fn the_same_angles_give_the_same_counts() {
    let angles: Vec<Angle> = (0..1000).map(|i| rad(i as f32 * 0.0137 - 3.0)).collect();
    let run = |mut encoder: WheelEncoder| -> Vec<EncoderReading> {
        angles
            .iter()
            .map(|&angle| encoder.sample(angle, dt()))
            .collect()
    };
    assert_eq!(run(encoder(4096)), run(encoder(4096)));
}

#[test]
fn angle_of_gives_the_lower_edge_of_a_count() {
    let encoder = encoder(2048);
    for count in [-3000_i64, -1, 0, 1, 1500, 40_000] {
        let lower = encoder.angle_of(count).get();
        let upper = encoder.angle_of(count + 1).get();
        let middle = mid_step(count, 2048).get();
        assert!(lower < middle && middle < upper, "{lower} {middle} {upper}");
    }
    assert_eq!(encoder.angle_of(2048).get(), TAU);
}

#[test]
#[should_panic(expected = "the wheel angle must be finite")]
fn an_infinite_angle_is_refused() {
    encoder(100).sample(rad(f32::INFINITY), dt());
}
