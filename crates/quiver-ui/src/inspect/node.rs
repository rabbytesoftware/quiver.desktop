use gpui::SharedString;

use super::Kind;

#[derive(Debug, Clone)]
pub struct Node {
    pub id: SharedString,
    pub kind: Kind,
    pub label: SharedString,
    pub enabled: bool,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub state: SharedString,
}
