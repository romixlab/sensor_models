# sensor_models_range

A rangefinder model: the distance a time-of-flight or infrared sensor reports for a true distance.

`RangeFinder::sample` takes the true distance from the simulator, for example from a raycast, and returns a `RangeReading`:

1. Gaussian noise is added, with a standard deviation σ = a + b·d that grows with the distance d.
2. The noisy distance is rounded to the sensor's resolution.
3. A result outside the minimum and maximum range is `RangeReading::NoReading`, which says whether it was too near or too far.

The configuration is a plain `RangeConfig` struct with `exact_units` quantities. The noise comes from a `sensor_models_noise::NoiseSource` that belongs to this sensor alone, so the same seed gives the same readings.

The model has no beam width yet: it reads the distance along one ray.

`no_std`, no allocation.
