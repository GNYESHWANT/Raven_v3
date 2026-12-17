#[derive(Debug, Clone, PartialEq)]
pub struct NormalizedReading {
    pub sensor_id: String,
    pub normalized_value: f64,
    pub timestamp_ns: u128,
    pub sequence_number: u64,
    pub valid: bool,
}

pub fn normalize_range(value: f64, valid_min: f64, valid_max: f64) -> Option<f64> {
    if !value.is_finite()
        || !valid_min.is_finite()
        || !valid_max.is_finite()
        || valid_max <= valid_min
    {
        return None;
    }
    if value < valid_min || value > valid_max {
        return None;
    }
    Some((value - valid_min) / (valid_max - valid_min))
}
