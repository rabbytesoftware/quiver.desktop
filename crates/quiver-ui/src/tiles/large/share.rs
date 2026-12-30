pub(super) struct Share {
    pub of_width: f32,
    pub least: f32,
    pub most: f32,
}

impl Share {
    pub fn of(
        &self,
        width: f32,
    ) -> f32 {
        (width * self.of_width).clamp(self.least, self.most)
    }
}
