use gpui::{Bounds, Pixels};

use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::trip::DrawFn;

pub(super) struct Aloft {
    pub bounds: Bounds<Pixels>,
    pub view: Bounds<Pixels>,
    pub share: f32,
    pub looks: [ArtLook; 2],
    pub draw: DrawFn,
}
