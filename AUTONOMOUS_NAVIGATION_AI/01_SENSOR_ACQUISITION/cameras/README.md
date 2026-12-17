# Camera acquisition

The camera adapter uses a per-camera `CameraReader` interface. The front, rear,
left, and right cameras must not share calibration or robot transforms.

Hardware implementations must provide device ID, resolution, frame rate,
camera matrix, distortion coefficients, and camera-to-robot transform before
readings are considered valid.
