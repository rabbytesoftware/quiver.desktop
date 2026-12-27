use gpui::{EntityId, SharedString};

#[derive(Debug, Clone, PartialEq)]
pub struct AskedTint {
    pub hue: f32,
    pub icon: Option<SharedString>,
    pub asker: EntityId,
}
