# Module 01 - Sensor Acquisition

## Purpose

This module provides common sensor-reading structures and hardware-independent
device adapters for four cameras, ultrasonic sensors, the MPU6050 IMU, and eight
potentiometer channels.

Inputs: Module 00 JSON configuration and hardware adapter implementations.

Outputs: timestamped, sequence-numbered `SensorReading` values and raw
camera/IMU/potentiometer adapter structures.

## Folder structure

```text
01_SENSOR_ACQUISITION/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── device_interfaces.rs
│   ├── sensor_registry.rs
│   └── timestamping.rs
├── cameras/README.md
├── ultrasonic/README.md
├── imu/README.md
├── potentiometers/README.md
├── sensor_registry/README.md
├── timestamping/README.md
├── device_interfaces/README.md
└── tests/README.md
```

## Installation

Linux/Raspberry Pi:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup default stable
```

Windows development PC:

```powershell
winget install Rustlang.Rustup
```

Then run:

```bash
cd AUTONOMOUS_NAVIGATION_AI/01_SENSOR_ACQUISITION
cargo build
```

## Execution

The dummy runner loads the active 12-sensor profile and prints synthetic readings:

```bash
cargo run
```

Expected: the active profile is `12`, the sensor count is `12`, and readings
for `ultrasonic_01` through `ultrasonic_GY_12` are printed.

## Testing

```bash
cargo test
```

No physical hardware is required for registry or dummy adapter tests.

## Integration contract

- Consumes configuration from `00_PROJECT_CONFIGURATION`.
- Produces `SensorReading` values for Module 02 preprocessing.
- Camera data remains an independent frame and must not be merged with scalar
  sensors unless coordinate frames and timestamps are compatible.
- VCU communication is separate from sensor acquisition and belongs in Module
  13.

## Completion checklist

Implemented:

- Common sensor reading contract.
- Wall-clock timestamp and sequence number.
- Active profile loading for 12 or 16 sensors.
- GY IDs preserved from JSON.
- Camera, ultrasonic, IMU, and potentiometer interfaces.
- Dummy implementations.
- Stale-reading helper and health states.

Still unimplemented:

- Real GPIO/I2C/USB camera drivers.
- Physical MPU6050 bias calibration.
- Potentiometer ADC calibration.
- Serial/CAN hardware protocols.
