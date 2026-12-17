#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct FrameTransform {
    pub source_frame: &'static str,
    pub target_frame: &'static str,
    pub translation_x: f64,
    pub translation_y: f64,
    pub yaw_rad: f64,
}

impl FrameTransform {
    pub fn transform(&self, point: Point2D) -> Option<Point2D> {
        if !point.x.is_finite()
            || !point.y.is_finite()
            || !self.translation_x.is_finite()
            || !self.translation_y.is_finite()
            || !self.yaw_rad.is_finite()
        {
            return None;
        }
        let cosine = self.yaw_rad.cos();
        let sine = self.yaw_rad.sin();
        Some(Point2D {
            x: self.translation_x + cosine * point.x - sine * point.y,
            y: self.translation_y + sine * point.x + cosine * point.y,
        })
    }

    pub fn matches(&self, source_frame: &str, target_frame: &str) -> bool {
        self.source_frame == source_frame && self.target_frame == target_frame
    }
}
