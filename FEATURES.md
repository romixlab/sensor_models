# sensor_models features and roadmap

The single source of truth for what sensor_models does, what is broken and what is planned. [CHANGELOG.md](CHANGELOG.md) records what changed and when.

Status: done, partial, bug, planned, idea. IDs are stable: never renumbered or reused.

## Noise (`NOISE`)

- **NOISE-1 seeded-noise-source** (done)
  - `NoiseSource`: PCG32 (XSH-RR) seeded from the run's seed and a `StreamId`, both mixed through SplitMix64.
  - `StreamId::from_name` hashes a channel name with FNV-1a, so a name gives the same stream in every build.
  - Draws: 32 bits, uniform in `[0, 1)` and `[low, high]`, standard normal and normal (Box-Muller in `f64` through `libm`).
  - Where: `crates/sensor_models_noise/`.
  - Tested: `pcg32_matches_the_reference_implementation`, `a_streams_draws_do_not_depend_on_other_streams`,
    `the_draws_of_seed_0_stream_0_stay_as_recorded`, the distribution tests.

## Configs (`CFG`)

- **CFG-1 recorded-configs** (idea)
  - shrink_wrap derives for the config structs behind a cargo feature, so a simulator can record the sensor setup of
    a run beside its readings. The configs are plain types without serde until a user records them.

## Rangefinder (`RANGE`)

- **RANGE-1 noise-limits-resolution** (done)
  - `RangeFinder::sample(truth, dt)`: Gaussian noise with σ = a + b·d, rounded to `resolution`, then checked
    against `range_min` and `range_max`.
  - Outside the range the reading is `RangeReading::NoReading(TooNear | TooFar)`. The limits apply to the noisy,
    rounded distance; an infinite truth (nothing hit) reads as too far.
  - `RangeConfig` is a plain struct of `exact_units` quantities, checked by `RangeFinder::new`.
  - Where: `crates/sensor_models_range/`.
  - Tested: `the_noise_is_unbiased_with_sigma_growing_with_distance`, `readings_are_multiples_of_the_resolution`,
    `outside_the_range_there_is_no_reading`, `invalid_configs_are_refused`.
- **RANGE-2 beam-cone** (planned)
  - A beam of a set width: the nearest surface within the cone, from several rays the simulator casts.
- **RANGE-3 incidence-and-surface** (idea)
  - Noise and dropouts that depend on the angle of incidence and the surface's reflectivity.
- **RANGE-4 rate-and-latency** (idea)
  - The sensor's own measurement rate and latency: a reading of a past truth, held between measurements.

## Wheel encoder (`ENC`)

- **ENC-1 counts-from-angle** (done)
  - `WheelEncoder::sample(truth, dt)`: the count is the unwrapped wheel angle in steps of a turn over
    `counts_per_turn`, rounded down, with the change since the previous sample.
  - `angle_of(count)` gives the angle where a count begins.
  - Where: `crates/sensor_models_encoder/`.
  - Tested: `the_count_is_the_angle_in_whole_steps_rounded_down`, `delta_is_the_change_since_the_previous_sample`,
    `angle_of_gives_the_lower_edge_of_a_count`.
- **ENC-2 count-noise** (planned)
  - Missed and extra counts drawn from a `NoiseSource`, and edge jitter near a step's boundary.
- **ENC-3 counter-width** (idea)
  - A hardware counter of 16 or 32 bits that wraps, as a firmware reads it.

## Inertial measurement unit (`IMU`)

- **IMU-1 gyroscope** (done)
  - `Gyroscope::sample(truth, dt)`: one axis, the truth plus a constant bias, white noise and quantisation.
  - The bias is the noise stream's first draw, uniform within `±bias_max`, and stays for the whole run.
  - White noise from a density in (rad/s)/√Hz: a sample over `dt` has σ = density / √dt.
  - Where: `crates/sensor_models_imu/`.
  - Tested: `without_noise_the_bias_stays_constant_over_a_run`, `the_bias_lies_within_bias_max_and_differs_by_seed`,
    `the_noise_sigma_is_the_density_over_the_root_of_dt`, `readings_are_multiples_of_the_resolution`.
- **IMU-2 accelerometer** (done)
  - `Accelerometer::sample(truth, dt)`: one axis, white noise from a density in (m/s²)/√Hz and quantisation.
  - Where: `crates/sensor_models_imu/`.
  - Tested: `the_noise_sigma_is_the_density_over_the_root_of_dt`, `readings_are_multiples_of_the_resolution`.
- **IMU-3 bias-instability** (planned)
  - A bias that wanders during a run: a random walk or a first-order Gauss-Markov process from the noise stream.
- **IMU-4 full-scale-range** (planned)
  - Readings saturate at the sensor's full-scale range.
- **IMU-5 scale-factor-and-alignment** (idea)
  - Scale factor error, cross-axis sensitivity and misalignment for a three-axis unit.
- **IMU-6 accelerometer-bias** (planned)
  - A seeded constant bias for the accelerometer, as the gyroscope has.
