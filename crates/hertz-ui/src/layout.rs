//! Platform-neutral layout types.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constraints {
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub x: f32,
    pub y: f32,
    pub size: Size,
}
impl Constraints {
    #[must_use]
    pub fn is_valid(self) -> bool {
        [
            self.min_width,
            self.max_width,
            self.min_height,
            self.max_height,
        ]
        .iter()
        .all(|v| v.is_finite())
            && self.min_width >= 0.0
            && self.min_height >= 0.0
            && self.max_width >= self.min_width
            && self.max_height >= self.min_height
    }
}
