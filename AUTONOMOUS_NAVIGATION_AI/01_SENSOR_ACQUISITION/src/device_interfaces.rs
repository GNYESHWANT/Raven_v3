use crate::timestamping::{SensorHealth, SensorReading, TimestampClock};

pub trait CameraReader: Send {
    fn camera_id(&self) -> &str;
    fn read_frame(&mut self) -> Result<CameraFrame, String>;
}

pub trait UltrasonicReader: Send {
    fn read(&mut self, sensor_id: &str) -> Result<f64, String>;
}

pub trait ImuReader: Send {
    fn read(&mut self) -> Result<ImuReading, String>;
}

pub trait PotentiometerReader: Send {
    fn read_channel(&mut self, channel_id: &str) -> Result<f64, String>;
}

#[derive(Debug, Clone)]
pub struct CameraFrame {
    pub camera_id: String,
    pub timestamp_ns: u128,
    pub width: u32,
    pub height: u32,
    pub pixel_format: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ImuReading {
    pub acceleration_mps2: [f64; 3],
    pub angular_velocity_rps: [f64; 3],
}

#[derive(Debug, Clone)]
pub struct PotentiometerReading {
    pub channel_id: String,
    pub normalized_value: f64,
    pub reading: SensorReading,
}

pub struct DummyUltrasonicReader {
    clock: TimestampClock,
}

impl DummyUltrasonicReader {
    pub fn new() -> Self {
        Self {
            clock: TimestampClock::new(),
        }
    }

    pub fn reading(&mut self, sensor_id: &str, distance_m: f64, units: &str) -> SensorReading {
        let valid = distance_m.is_finite() && distance_m >= 0.02 && distance_m <= 4.0;
        self.clock.create(
            sensor_id,
            "ultrasonic",
            distance_m,
            units,
            "robot/base",
            valid,
            if valid {
                SensorHealth::Healthy
            } else {
                SensorHealth::Degraded
            },
        )
    }
}

impl UltrasonicReader for DummyUltrasonicReader {
    fn read(&mut self, sensor_id: &str) -> Result<f64, String> {
        if sensor_id.is_empty() {
            Err("ultrasonic sensor ID cannot be empty".into())
        } else {
            Ok(1.0)
        }
    }
}

pub struct DummyCameraReader {
    camera_id: String,
}

impl DummyCameraReader {
    pub fn new(camera_id: impl Into<String>) -> Self {
        Self {
            camera_id: camera_id.into(),
        }
    }
}

impl CameraReader for DummyCameraReader {
    fn camera_id(&self) -> &str {
        &self.camera_id
    }

    fn read_frame(&mut self) -> Result<CameraFrame, String> {
        Ok(CameraFrame {
            camera_id: self.camera_id.clone(),
            timestamp_ns: TimestampClock::timestamp_ns(),
            width: 0,
            height: 0,
            pixel_format: "not_configured".into(),
            data: Vec::new(),
        })
    }
}

pub struct DummyImuReader {
    clock: TimestampClock,
}

impl DummyImuReader {
    pub fn new() -> Self {
        Self {
            clock: TimestampClock::new(),
        }
    }

    pub fn readings(&mut self) -> (SensorReading, SensorReading) {
        let acceleration = self.clock.create(
            "imu_mpu6050_acceleration",
            "imu_accelerometer",
            9.81,
            "m/s^2",
            "robot/imu",
            true,
            SensorHealth::Healthy,
        );
        let angular_velocity = self.clock.create(
            "imu_mpu6050_gyroscope",
            "imu_gyroscope",
            0.0,
            "rad/s",
            "robot/imu",
            true,
            SensorHealth::Healthy,
        );
        (acceleration, angular_velocity)
    }
}

impl ImuReader for DummyImuReader {
    fn read(&mut self) -> Result<ImuReading, String> {
        Ok(ImuReading {
            acceleration_mps2: [0.0, 0.0, 9.81],
            angular_velocity_rps: [0.0, 0.0, 0.0],
        })
    }
}

pub struct DummyPotentiometerReader {
    clock: TimestampClock,
}

impl DummyPotentiometerReader {
    pub fn new() -> Self {
        Self {
            clock: TimestampClock::new(),
        }
    }

    pub fn reading(&mut self, channel_id: &str, normalized_value: f64) -> PotentiometerReading {
        let valid = normalized_value.is_finite() && (0.0..=1.0).contains(&normalized_value);
        let reading = self.clock.create(
            channel_id,
            "potentiometer",
            normalized_value,
            "normalized",
            "robot",
            valid,
            if valid {
                SensorHealth::Healthy
            } else {
                SensorHealth::Degraded
            },
        );
        PotentiometerReading {
            channel_id: channel_id.into(),
            normalized_value,
            reading,
        }
    }
}

impl PotentiometerReader for DummyPotentiometerReader {
    fn read_channel(&mut self, channel_id: &str) -> Result<f64, String> {
        if channel_id.is_empty() {
            Err("potentiometer channel ID cannot be empty".into())
        } else {
            Ok(0.5)
        }
    }
}
