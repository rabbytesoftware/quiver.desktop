use gpui::{Bounds, Pixels};

use crate::motion::flight::trip::DrawFn;

pub(super) struct Aloft {
    pub bounds: Bounds<Pixels>,
    pub view: Bounds<Pixels>,
    pub share: f32,
    pub draw: DrawFn,
}
