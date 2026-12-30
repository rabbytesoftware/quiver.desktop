use gpui::SharedString;

use crate::motion::flights::landing::Landing;
use crate::motion::flights::overlay::Overlay;
use crate::motion::flights::place::Place;
use crate::motion::flights::trip::DrawFn;

#[derive(Clone)]
pub(super) struct Standing {
    pub name: SharedString,
    pub place: Place,
    pub landing: Landing,
    pub draw: DrawFn,
    pub overlay: Overlay,
}
