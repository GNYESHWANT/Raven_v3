use sensor_acquisition::{SensorHealth, SensorReading};

#[derive(Debug, Clone, Copy)]
pub struct ValidationPolicy {
    pub stale_limit_ns: u128,
    pub minimum_value: f64,
    pub maximum_value: f64,
}

pub fn validate_reading(reading: &SensorReading, now_ns: u128, policy: ValidationPolicy) -> bool {
    if !reading.valid
        || !reading.value.is_finite()
        || reading.health == SensorHealth::Failed
        || reading.health == SensorHealth::Unknown
        || reading.is_stale(now_ns, policy.stale_limit_ns)
    {
        return false;
    }
    reading.value >= policy.minimum_value && reading.value <= policy.maximum_value
}
