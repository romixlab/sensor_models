# sensor_models

[![CI](https://github.com/romixlab/sensor_models/actions/workflows/ci.yml/badge.svg)](https://github.com/romixlab/sensor_models/actions/workflows/ci.yml)

[![spirit level](.github/spl-badge.svg)](https://spl.vhrd.tech/tiers/small-workspace/)

Reusable sensor models for robot simulators: rangefinders, wheel encoders and an IMU, each with seeded noise so a run is reproducible.

A model turns a true value from the simulator, such as a distance or a yaw rate, into the reading a real sensor gives. The reading carries noise, quantisation and range limits. Each model is a crate of its own, `no_std` and without allocation, so a simulator or a firmware test takes only what it uses.

| Crate | What it models |
|---|---|
| [`sensor_models_imu`](crates/sensor_models_imu) | Gyroscope with a seeded constant bias and accelerometer: white noise, resolution |
| [`sensor_models_noise`](crates/sensor_models_noise) | Seeded noise streams, one per sensor channel |
| [`sensor_models_encoder`](crates/sensor_models_encoder) | Wheel encoders: counts from a wheel angle |
| [`sensor_models_range`](crates/sensor_models_range) | Rangefinders: noise growing with distance, range limits, resolution |

## Reproducible noise

Every model draws its noise from a `NoiseSource` made from the run's seed and a stream for that channel. The same seed gives the same readings on every run and every target. Each channel has its own stream, so adding a sensor does not change the noise of the others.

## Licence

Licensed under either of Apache License 2.0 or MIT license, at your option.
