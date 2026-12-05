# Working on sensor_models

Guidance for AI agents and contributors. Read this before changing code.

sensor_models holds reusable sensor models for robot simulators. Each model turns a true value from the simulator into what a real sensor would report: with noise, quantisation and limits. Each model is a crate of its own, so a simulator takes only the sensors it has.

## FEATURES.md and CHANGELOG.md

- [FEATURES.md](FEATURES.md) is the single source of truth for what is done, broken and planned, with stable IDs per area (`NOISE-1`, `RANGE-1`). Read the area before starting; update the entry in the same commit as the code. Never renumber or reuse an ID.
- [CHANGELOG.md](CHANGELOG.md) gets an entry under `## [Unreleased]` for every change a user would notice, in the same commit. An entry is one line of 20 words at most, with the feature ID.
- Every version gets its own CHANGELOG section, written when it is released. Work commits never change the version.
- Planned work in code is `TODO(ID)` with a FEATURES.md ID; no bare `TODO`.

## Layout

| Path | What |
|---|---|
| `crates/sensor_models_noise/` | `NoiseSource`: a seeded PCG32 stream per channel, uniform and Gaussian draws |
| `crates/sensor_models_range/` | `RangeFinder`: distance noise growing with distance, range limits, quantisation |
| `crates/sensor_models_encoder/` | `WheelEncoder`: counts from a wheel angle |
| `crates/sensor_models_imu/` | `Gyroscope` and `Accelerometer`: bias, white noise, quantisation |
| `crates/sensor_models_testkit/` | Test helpers (sample statistics); not published |

## The shape of a model

- A plain config struct with public fields, validated by the model's `new`, which returns a typed error.
- `sample(&mut self, truth, dt) -> Reading`: one reading from one true value. `dt` is the time since the previous sample.
- Quantities are `exact_units` types with `f32` storage (`Fixed<Meter, One, f32>`), as simulators keep them.
- Noise comes from a `NoiseSource` the caller makes with the run's seed and a stream per channel. A model never shares a source with another channel.

## Determinism

- The same seed and the same truths give the same readings, bit for bit, on every target.
- Float transcendentals (`sqrt`, `log`, `cos`, rounding) go through `libm`, never the platform's maths library.
- A change that alters the draws of an existing seed is a breaking change: the golden test in `sensor_models_noise` says so.

## Commands

```sh
just test       # cargo nextest, doctests and a no_std build for thumbv7em-none-eabihf
just lint       # spl check: rustfmt, Clippy, deny, machete, typos, taplo and the rest
just install    # a library: builds the workspace with the deploy profile, nothing goes on PATH
```

`just jobs=N RECIPE` caps build and test parallelism for one run.

## Rules

- `spirit_level.toml` sets the lints (`spl check`, run by `just lint`). `spl explain LINT` says why and how to fix a finding. Fix the cause; waive only where the code is right, with a reason.
- Edition 2024, toolchain pinned in `rust-toolchain.toml`. Dependencies come from `[workspace.dependencies]`; every crate has `[lints] workspace = true`.
- Every library crate is `#![no_std]` without allocation. No unsafe code.
- Tests: one integration-test binary per crate, `tests/it/main.rs`. Statistical tests use fixed seeds and enough samples that the tolerance is several standard errors wide.
- Quantities carry an `exact_units` type, compound units included (`Per<AngularVelocity, Sqrt<Hertz>>`), and no unit suffix. A plain number has its unit last in its name (`step_m`).
- Commits: `type(scope): change`, imperative, 60 characters at most, a `Tested:` line in the body.
- Public repository: neutral wording in code, docs and commits.
