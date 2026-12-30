use quiver_state::library::placement::DropTarget;

pub(super) struct RowPlace {
    pub target: DropTarget,
    pub earliest: f32,
    pub top: f32,
    pub height: f32,
}

impl RowPlace {
    pub fn along(
        &self,
        y: f32,
    ) -> f32 {
        ((y - self.top) / self.height).max(self.earliest)
    }
}
