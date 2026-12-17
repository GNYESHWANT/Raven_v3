#[derive(Debug, Clone, Copy)]
pub struct LinearCalibration {
    pub input_min: f64,
    pub input_max: f64,
    pub output_min: f64,
    pub output_max: f64,
}

impl LinearCalibration {
    pub fn apply(&self, input: f64) -> Option<f64> {
        if !input.is_finite()
            || !self.input_min.is_finite()
            || !self.input_max.is_finite()
            || self.input_max <= self.input_min
        {
            return None;
        }
        if input < self.input_min || input > self.input_max {
            return None;
        }
        let ratio = (input - self.input_min) / (self.input_max - self.input_min);
        Some(self.output_min + ratio * (self.output_max - self.output_min))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PotentiometerCalibration {
    pub adc_min: f64,
    pub adc_max: f64,
    pub physical_min: f64,
    pub physical_max: f64,
}

impl PotentiometerCalibration {
    pub fn calibrate(&self, adc_value: f64) -> Option<f64> {
        LinearCalibration {
            input_min: self.adc_min,
            input_max: self.adc_max,
            output_min: self.physical_min,
            output_max: self.physical_max,
        }
        .apply(adc_value)
    }

    pub fn reject_wheel_encoder_assumption(&self) -> bool {
        self.adc_min.is_finite() && self.adc_max.is_finite()
    }
}
