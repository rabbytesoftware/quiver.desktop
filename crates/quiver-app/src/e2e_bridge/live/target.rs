pub struct Target {
    pub window: String,
    pub x: f32,
    pub y: f32,
}

impl Target {
    pub fn pixel(&self) -> (i32, i32) {
        (self.x.round() as i32, self.y.round() as i32)
    }
}
