# sensor_models_encoder

A wheel encoder model: the count an incremental encoder reports for a true wheel angle.

`WheelEncoder::sample` takes the wheel's accumulated angle from the simulator and returns an `EncoderReading`: the count since the start and the change since the previous sample. The count is the angle in whole steps of one turn over `counts_per_turn`, rounded down, so it changes exactly where the wheel crosses an edge.

The model has no count noise yet: the same angle always gives the same count.

`no_std`, no allocation.
