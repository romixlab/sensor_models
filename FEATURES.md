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

## Wheel encoder (`ENC`)

## Inertial measurement unit (`IMU`)
