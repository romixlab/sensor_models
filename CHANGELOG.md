# Changelog

All notable changes to this project are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Cargo workspace with spirit_level checks, the standard `just` recipes and CI running `just lint` and `just test`.
- `sensor_models_noise`: seeded PCG32 noise streams per sensor channel, uniform and Gaussian draws (NOISE-1).
- `sensor_models_range`: rangefinder with distance-dependent noise, range limits and resolution (RANGE-1).
- `sensor_models_encoder`: wheel encoder counts and deltas from a true wheel angle (ENC-1).
- `sensor_models_imu`: gyroscope with a seeded constant bias, and accelerometer, with white noise and resolution (IMU-1, IMU-2).
