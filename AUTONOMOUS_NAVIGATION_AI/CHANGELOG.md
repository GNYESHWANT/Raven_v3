# Changelog

## Unreleased

### Module 00 — Project Configuration

- Added validated JSON configuration for system, cameras, IMU,
  potentiometers, VCU, ultrasonic sensors, navigation, PPO, communication,
  development PC, and Raspberry Pi 5 deployment.
- Set 12 ultrasonic sensors as the active profile while retaining the 16-sensor
  profile without inventing an unconfirmed mounting layout.
- Added explicit unresolved markers for the `GY` front notation, potentiometer
  mappings, VCU protocol, CAN IDs, UART payload, and camera/IMU calibration.
- Added a standard-library Python configuration loader and unit tests.
