use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorHealth {
    Healthy,
    Degraded,
    Failed,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorReading {
    pub sensor_id: String,
    pub sensor_type: String,
    pub timestamp_ns: u128,
    pub sequence_number: u64,
    pub value: f64,
    pub physical_units: String,
    pub coordinate_frame: String,
    pub valid: bool,
    pub health: SensorHealth,
}

impl SensorReading {
    pub fn is_stale(&self, now_ns: u128, stale_limit_ns: u128) -> bool {
        now_ns.saturating_sub(self.timestamp_ns) > stale_limit_ns
    }
}

#[derive(Debug, Default)]
pub struct TimestampClock {
    next_sequence: u64,
}

impl TimestampClock {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn timestamp_ns() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    }

    pub fn create(
        &mut self,
        sensor_id: impl Into<String>,
        sensor_type: impl Into<String>,
        value: f64,
        physical_units: impl Into<String>,
        coordinate_frame: impl Into<String>,
        valid: bool,
        health: SensorHealth,
    ) -> SensorReading {
        self.next_sequence = self.next_sequence.wrapping_add(1);
        SensorReading {
            sensor_id: sensor_id.into(),
            sensor_type: sensor_type.into(),
            timestamp_ns: Self::timestamp_ns(),
            sequence_number: self.next_sequence,
            value,
            physical_units: physical_units.into(),
            coordinate_frame: coordinate_frame.into(),
            valid,
            health,
        }
    }
}
