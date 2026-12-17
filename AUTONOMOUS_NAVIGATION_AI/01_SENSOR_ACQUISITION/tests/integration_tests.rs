use sensor_acquisition::{
    CameraReader, DummyCameraReader, DummyImuReader, DummyPotentiometerReader,
    DummyUltrasonicReader, ImuReader, PotentiometerReader, SensorRegistry, UltrasonicReader,
};

fn module_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

#[test]
fn loads_active_12_sensor_profile() {
    let registry = SensorRegistry::load(module_root()).expect("registry should load");

    assert_eq!(registry.active_profile_name(), "12");
    assert_eq!(registry.active_profile().sensor_count, 12);
    assert_eq!(registry.active_profile().sensor_ids.len(), 12);
    assert_eq!(registry.active_profile().sensor_ids[10], "ultrasonic_GY_11");
    assert_eq!(registry.active_profile().sensor_ids[11], "ultrasonic_GY_12");
    assert_eq!(registry.measurement_units(), "m");
}

#[test]
fn rejects_empty_ultrasonic_sensor_id() {
    let mut reader = DummyUltrasonicReader::new();
    assert!(reader.read("").is_err());
}

#[test]
fn marks_out_of_range_ultrasonic_reading_invalid() {
    let mut reader = DummyUltrasonicReader::new();
    let reading = reader.reading("ultrasonic_01", -0.1, "m");

    assert!(!reading.valid);
}

#[test]
fn creates_sequence_numbered_readings() {
    let mut reader = DummyUltrasonicReader::new();
    let first = reader.reading("ultrasonic_01", 1.0, "m");
    let second = reader.reading("ultrasonic_02", 1.2, "m");

    assert_eq!(first.sequence_number, 1);
    assert_eq!(second.sequence_number, 2);
    assert!(second.timestamp_ns >= first.timestamp_ns);
}

#[test]
fn detects_stale_readings() {
    let mut reader = DummyUltrasonicReader::new();
    let reading = reader.reading("ultrasonic_01", 1.0, "m");

    assert!(reading.is_stale(reading.timestamp_ns + 2_000_000_000, 1_000_000_000));
    assert!(!reading.is_stale(reading.timestamp_ns + 500_000_000, 1_000_000_000));
}

#[test]
fn dummy_device_interfaces_operate_without_hardware() {
    let mut camera = DummyCameraReader::new("front");
    let mut imu = DummyImuReader::new();
    let mut potentiometers = DummyPotentiometerReader::new();

    assert_eq!(camera.camera_id(), "front");
    assert_eq!(camera.read_frame().unwrap().camera_id, "front");
    assert_eq!(imu.read().unwrap().acceleration_mps2[2], 9.81);
    assert_eq!(potentiometers.read_channel("pot_01").unwrap(), 0.5);
    assert!(potentiometers.reading("pot_01", 0.5).reading.valid);
}
