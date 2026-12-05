# sensor_models features and roadmap

The single source of truth for what sensor_models does, what is broken and what is planned. [CHANGELOG.md](CHANGELOG.md) records what changed and when.

Status: done, partial, bug, planned, idea. IDs are stable: never renumbered or reused.

## Noise (`NOISE`)

## Configs (`CFG`)

- **CFG-1 recorded-configs** (idea)
  - shrink_wrap derives for the config structs behind a cargo feature, so a simulator can record the sensor setup of
    a run beside its readings. The configs are plain types without serde until a user records them.

## Rangefinder (`RANGE`)

## Wheel encoder (`ENC`)

## Inertial measurement unit (`IMU`)
