# IMU acquisition

The IMU adapter exposes accelerometer and gyroscope measurements in separate
sensor readings. Calibration and bias handling belong in preprocessing/module
02, while this module only owns acquisition and hardware interfaces.
