use data_preprocessing::{MovingAverageFilter, TimeSynchronizer, ValidationPolicy};
use sensor_acquisition::{DummyUltrasonicReader, SensorHealth, TimestampClock};

fn main() {
    let mut ultrasonic = DummyUltrasonicReader::new();
    let mut average = MovingAverageFilter::new(3).expect("valid filter size");
    let synchronizer = TimeSynchronizer::new(10_000_000).expect("valid synchronization tolerance");
    let mut clock = TimestampClock::new();

    let readings = vec![
        ultrasonic.reading("ultrasonic_01", 1.1, "m"),
        ultrasonic.reading("ultrasonic_GY_11", 1.3, "m"),
        clock.create(
            "imu_mpu6050",
            "imu",
            9.81,
            "m/s^2",
            "robot/imu",
            true,
            SensorHealth::Healthy,
        ),
    ];

    let batch = synchronizer.synchronize(&readings);
    let filtered = average.update(1.1);
    println!(
        "synchronized_batch={}",
        batch.map_or(0, |batch| batch.readings.len())
    );
    println!("moving_average={}", filtered.unwrap_or(f64::NAN));

    let policy = ValidationPolicy {
        stale_limit_ns: 1_000_000_000,
        minimum_value: 0.02,
        maximum_value: 4.0,
    };
    let now = TimestampClock::timestamp_ns();
    println!(
        "ultrasonic_valid={}",
        data_preprocessing::validate_reading(&readings[0], now, policy)
    );
}
