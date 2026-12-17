use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct MovingAverageFilter {
    window_size: usize,
    values: VecDeque<f64>,
}

impl MovingAverageFilter {
    pub fn new(window_size: usize) -> Result<Self, &'static str> {
        if window_size == 0 {
            return Err("moving-average window size must be greater than zero");
        }
        Ok(Self {
            window_size,
            values: VecDeque::with_capacity(window_size),
        })
    }

    pub fn update(&mut self, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        if self.values.len() == self.window_size {
            self.values.pop_front();
        }
        self.values.push_back(value);
        Some(self.values.iter().sum::<f64>() / self.values.len() as f64)
    }

    pub fn reset(&mut self) {
        self.values.clear();
    }
}

#[derive(Debug, Clone)]
pub struct MedianFilter {
    window_size: usize,
    values: VecDeque<f64>,
}

impl MedianFilter {
    pub fn new(window_size: usize) -> Result<Self, &'static str> {
        if window_size == 0 {
            return Err("median window size must be greater than zero");
        }
        Ok(Self {
            window_size,
            values: VecDeque::with_capacity(window_size),
        })
    }

    pub fn update(&mut self, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        if self.values.len() == self.window_size {
            self.values.pop_front();
        }
        self.values.push_back(value);
        let mut sorted: Vec<f64> = self.values.iter().copied().collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let middle = sorted.len() / 2;
        if sorted.len() % 2 == 0 {
            Some((sorted[middle - 1] + sorted[middle]) / 2.0)
        } else {
            Some(sorted[middle])
        }
    }

    pub fn reset(&mut self) {
        self.values.clear();
    }
}
