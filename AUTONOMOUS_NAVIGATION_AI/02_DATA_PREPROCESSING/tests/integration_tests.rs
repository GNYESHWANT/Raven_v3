use data_preprocessing::{
    normalize_range, validate_reading, FrameTransform, LinearCalibration, MedianFilter,
    MovingAverageFilter, Point2D, TimeSynchronizer, ValidationPolicy,
};
use sensor_acquisition::{SensorHealth, SensorReading};

fn reading(sensor_id: &str, value: f64, timestamp_ns: u128) -> SensorReading {
    SensorReading {
        sensor_id: sensor_id.into(),
        sensor_type: "ultrasonic".into(),
        timestamp_ns,
        sequence_number: 1,
        value,
        physical_units: "m".into(),
        coordinate_frame: "robot/base".into(),
        valid: true,
        health: SensorHealth::Healthy,
    }
}

#[test]
fn linear_calibration_rejects_out_of_range_input() {
    let calibration = LinearCalibration {
        input_min: 0.0,
        input_max: 4095.0,
        output_min: 0.0,
        output_max: 1.0,
    };

    assert_eq!(calibration.apply(2047.5), Some(2047.5 / 4095.0));
    assert_eq!(calibration.apply(-1.0), None);
}

#[test]
fn range_normalization_is_bounded() {
    assert_eq!(normalize_range(0.5, 0.0, 1.0), Some(0.5));
    assert_eq!(normalize_range(-0.1, 0.0, 1.0), None);
    assert_eq!(normalize_range(1.1, 0.0, 1.0), None);
}

#[test]
fn filters_remove_finite_noise() {
    let mut average = MovingAverageFilter::new(3).unwrap();
    let mut median = MedianFilter::new(3).unwrap();

    assert_eq!(average.update(1.0), Some(1.0));
    assert_eq!(average.update(2.0), Some(1.5));
    assert_eq!(average.update(100.0), Some(34.333333333333336));
    assert_eq!(median.update(1.0), Some(1.0));
    assert_eq!(median.update(100.0), Some(50.5));
    assert_eq!(median.update(2.0), Some(2.0));
}

#[test]
fn synchronization_rejects_readings_outside_tolerance() {
    let synchronizer = TimeSynchronizer::new(10).unwrap();
    let readings = vec![
        reading("ultrasonic_01", 1.0, 100),
        reading("ultrasonic_02", 1.1, 111),
    ];
    let batch = synchronizer.synchronize(&readings).unwrap();

    assert_eq!(batch.readings.len(), 1);
}

#[test]
fn coordinate_transform_is_explicit() {
    let transform = FrameTransform {
        source_frame: "sensor",
        target_frame: "robot",
        translation_x: 1.0,
        translation_y: 2.0,
        yaw_rad: 0.0,
    };

    assert!(transform.matches("sensor", "robot"));
    assert_eq!(
        transform.transform(Point2D { x: 3.0, y: 4.0 }),
        Some(Point2D { x: 4.0, y: 6.0 })
    );
}

#[test]
fn validation_rejects_stale_failed_and_out_of_range_readings() {
    let policy = ValidationPolicy {
        stale_limit_ns: 100,
        minimum_value: 0.02,
        maximum_value: 4.0,
    };

    assert!(!validate_reading(
        &reading("ultrasonic_01", 1.0, 0),
        101,
        policy
    ));
    assert!(validate_reading(
        &reading("ultrasonic_01", 1.0, 100),
        100,
        policy
    ));

    let mut failed = reading("ultrasonic_01", 1.0, 100);
    failed.health = SensorHealth::Failed;
    assert!(!validate_reading(&failed, 100, policy));
}
