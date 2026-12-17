# Changelog

## Unreleased

### Test runner

- Added a root-level runner for all currently implemented module validation
  and test commands.

### Module 00 — Project Configuration

- Added validated JSON configuration for system, cameras, IMU,
  potentiometers, VCU, ultrasonic sensors, navigation, PPO, communication,
  development PC, and Raspberry Pi 5 deployment.
- Set 12 ultrasonic sensors as the active profile while retaining the 16-sensor
  profile without inventing an unconfirmed mounting layout.
- Added explicit unresolved markers for the `GY` front notation, potentiometer
  mappings, VCU protocol, CAN IDs, UART payload, and camera/IMU calibration.
- Added a standard-library Python configuration loader and unit tests.

### Module 01 — Sensor Acquisition

- Added a Rust sensor acquisition crate with a common sensor-reading contract,
  sequence numbers, timestamps, health states, stale-reading checks, and dummy
  hardware adapters.
- Added active ultrasonic profile loading with the updated GY sensor IDs.
- Added independent camera, ultrasonic, IMU, and potentiometer interfaces.
- Added 6 passing Rust integration tests.

### Module 02 — Data Preprocessing

- Added Rust linear and potentiometer calibration.
- Added moving-average and median filtering with non-finite-value rejection.
- Added bounded range normalization.
- Added timestamp synchronization and stale-reading validation.
- Added explicit 2-D frame transforms.
- Added 6 passing Rust integration tests.

### Module 03 — Dataset Engineering

- Added an immutable sensor dataset record schema.
- Added JSONL collection and deterministic SHA-256 dataset splitting.
- Added labeling, seeded numeric augmentation, validation, and version manifests.
- Added dummy dataset generation and validation tools.
- Added 6 passing Python unit tests.
