# Module 02 - Data Preprocessing

## Purpose

Preprocesses raw sensor readings from Module 01. It provides linear calibration,
potentiometer calibration, moving-average and median filtering, range
normalization, timestamp synchronization, coordinate transforms, stale-reading
detection, invalid-reading rejection, and sensor-health validation.

## Exact folder structure

```text
02_DATA_PREPROCESSING/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── calibration.rs
│   ├── filtering.rs
│   ├── normalization.rs
│   ├── synchronization.rs
│   ├── coordinate_transforms.rs
│   └── sensor_validation.rs
├── calibration/README.md
├── filtering/README.md
├── normalization/README.md
├── synchronization/README.md
├── coordinate_transforms/README.md
├── sensor_validation/README.md
└── tests/
    └── integration_tests.rs
```

## Installation

```bash
cd AUTONOMOUS_NAVIGATION_AI/02_DATA_PREPROCESSING
export PATH="$HOME/.cargo/bin:$PATH"
cargo build
```

Windows:

```powershell
cd AUTONOMOUS_NAVIGATION_AI\02_DATA_PREPROCESSING
cargo build
```

## Execution

```bash
cargo run
cargo test --all-targets
```

## Integration contract

Module 02 consumes `SensorReading` from Module 01 and produces validated,
filtered, normalized, and synchronized values for Module 03 dataset engineering
and Module 06 unified observations.

Potentiometer values are treated only as calibrated physical measurements.
They are not inferred to be wheel encoders.
