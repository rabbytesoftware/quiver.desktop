use gpui::SharedString;

use crate::motion::flights::art_look::ArtLook;
use crate::motion::flights::flight::Flight;

#[derive(Clone)]
pub struct Perch {
    pub(super) flight: Flight,
    pub(super) name: SharedString,
    pub(super) place: SharedString,
    pub(super) look: ArtLook,
}
