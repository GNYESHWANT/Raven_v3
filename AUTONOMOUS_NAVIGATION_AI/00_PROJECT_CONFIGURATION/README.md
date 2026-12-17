# Module 00 — Project Configuration

## Purpose

This module provides the shared hardware, sensor, navigation, RL, communication,
and deployment configuration for the ROS-free autonomous navigation system.

It must not infer unresolved hardware properties. Values that have not been
confirmed remain `null` or explicitly marked `unconfirmed`.

## Folder structure

```text
00_PROJECT_CONFIGURATION/
├── README.md
├── config/
│   └── system.json
├── hardware/
│   ├── cameras.json
│   ├── imu.json
│   ├── potentiometers.json
│   └── vcu.json
├── sensors/
│   └── ultrasonic.json
├── navigation/
│   └── modes.json
├── rl/
│   └── ppo.json
├── communication/
│   └── protocol.json
├── deployment/
│   ├── development_pc.json
│   └── raspberry_pi_5.json
├── python/project_config/
│   ├── __init__.py
│   ├── loader.py
│   └── models.py
├── tools/
│   └── validate_config.py
└── tests/
    └── test_project_config.py
```

## Installation

The Python loader uses only the Python standard library.

```bash
cd AUTONOMOUS_NAVIGATION_AI/00_PROJECT_CONFIGURATION
python3 -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip
```

Windows:

```powershell
cd AUTONOMOUS_NAVIGATION_AI\00_PROJECT_CONFIGURATION
py -m venv .venv
.venv\Scripts\Activate.ps1
py -m pip install --upgrade pip
```

## Execution

Validate the configuration:

```bash
python tools/validate_config.py
python -m unittest discover -s tests -v
```

Load the configuration from Python:

```python
from pathlib import Path
from project_config.loader import load_project_configuration

configuration = load_project_configuration(Path("."))
print(configuration.system["active_sensor_profile"])
```

## Required hardware confirmations

Before sensor acquisition implementation:

1. Confirm whether the robot physically uses 12 or 16 ultrasonic sensors.
2. Confirm the meaning and mounting role of `GY` in the front notation.
3. Confirm ultrasonic sensor models and mounting angles.
4. Confirm the MPU6050 interface and coordinate frame.
5. Confirm the eight potentiometer mechanical mappings and units.
6. Confirm whether each potentiometer is actually a wheel encoder or a separate position measurement.
7. Confirm STM32 USB-UART settings and payload format.
8. Confirm CAN availability, transceiver, IDs, bitrate, and pin assignments.
9. Confirm Master VCU / Slave VCU responsibilities.

## Integration contract

- Every later module receives this module's configuration root.
- Sensor modules consume `hardware/` and `sensors/`.
- Navigation and RL consume `navigation/modes.json` and `rl/ppo.json`.
- Communication modules consume `communication/protocol.json`.
- Deployment modules consume both deployment JSON files.
- Module 00 does not generate hardware commands or collect sensor data.

## Completion checklist

Implemented:

- Active 12-sensor default.
- Retained 16-sensor alternative.
- Separate camera, IMU, potentiometer, VCU, navigation, RL, communication, and deployment configuration.
- Explicit unresolved-hardware markers.
- Python JSON loader and cross-file validation.
- Configuration validation tool.
- Unit tests.

Still unimplemented:

- Verified hardware values.
- JSON Schema publication.
- Rust serde configuration loader.
- Calibration files populated by physical calibration.
