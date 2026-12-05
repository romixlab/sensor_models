# sensor_models_imu

Models of the two sensors of an inertial measurement unit, one axis each.

- `Gyroscope`: the true angular velocity plus a constant bias, white noise and quantisation. The bias is drawn once from the sensor's noise stream, uniformly within the configured maximum, and stays for the whole run.
- `Accelerometer`: the true acceleration plus white noise and quantisation.

The white noise is configured as a noise density, as datasheets give it. A sample over the time step dt has the standard deviation density / √dt.

A robot with a three-axis IMU makes one model per axis, each with its own `NoiseSource` stream, so every axis has its own bias and noise.

`no_std`, no allocation.
