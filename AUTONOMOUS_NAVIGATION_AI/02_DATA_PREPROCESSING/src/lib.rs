pub mod calibration;
pub mod coordinate_transforms;
pub mod filtering;
pub mod normalization;
pub mod sensor_validation;
pub mod synchronization;

pub use calibration::{LinearCalibration, PotentiometerCalibration};
pub use coordinate_transforms::{FrameTransform, Point2D};
pub use filtering::{MedianFilter, MovingAverageFilter};
pub use normalization::{normalize_range, NormalizedReading};
pub use sensor_validation::{validate_reading, ValidationPolicy};
pub use synchronization::{SynchronizedBatch, TimeSynchronizer};
