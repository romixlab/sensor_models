# sensor_models_noise

Seeded, deterministic noise for sensor models.

A `NoiseSource` is a PCG32 generator for one sensor channel, made from the run's seed and the channel's `StreamId`. It draws uniform and Gaussian values; the Gaussian draws use `libm`, so a seed gives the same values on every target.

Each channel owns its source. Adding a sensor, or sampling the sensors in another order, leaves every other channel's noise as it was.

```rust
use sensor_models_noise::{NoiseSource, StreamId};

let mut gyro_z = NoiseSource::new(7, StreamId::from_name("imu.gyro.z"));
let draw = gyro_z.normal(0.0, 0.01);
```

`no_std`, no allocation.
