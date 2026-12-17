use sensor_acquisition::SensorReading;

#[derive(Debug, Clone)]
pub struct SynchronizedBatch {
    pub reference_timestamp_ns: u128,
    pub tolerance_ns: u128,
    pub readings: Vec<SensorReading>,
}

#[derive(Debug, Clone)]
pub struct TimeSynchronizer {
    tolerance_ns: u128,
}

impl TimeSynchronizer {
    pub fn new(tolerance_ns: u128) -> Result<Self, &'static str> {
        if tolerance_ns == 0 {
            return Err("timestamp tolerance must be greater than zero");
        }
        Ok(Self { tolerance_ns })
    }

    pub fn synchronize(&self, readings: &[SensorReading]) -> Option<SynchronizedBatch> {
        if readings.is_empty() {
            return None;
        }
        let reference_timestamp_ns = readings
            .iter()
            .map(|reading| reading.timestamp_ns)
            .min()
            .unwrap_or_default();

        let synchronized: Vec<SensorReading> = readings
            .iter()
            .filter(|reading| {
                reading.timestamp_ns.abs_diff(reference_timestamp_ns) <= self.tolerance_ns
            })
            .cloned()
            .collect();

        if synchronized.is_empty() {
            None
        } else {
            Some(SynchronizedBatch {
                reference_timestamp_ns,
                tolerance_ns: self.tolerance_ns,
                readings: synchronized,
            })
        }
    }
}
