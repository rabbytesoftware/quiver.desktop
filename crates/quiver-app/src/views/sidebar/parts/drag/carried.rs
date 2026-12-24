use quiver_state::library::placement::Dragged;

use super::CarriedFolder;
use crate::views::carried_arrow::{CarriedArrow, CarriedFrom};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::views::sidebar) struct Carried {
    pub host: String,
    pub dragged: Dragged,
    pub came_from: CarriedFrom,
    pub stays_with_its_app: bool,
}

impl From<&CarriedArrow> for Carried {
    fn from(arrow: &CarriedArrow) -> Self {
        Self {
            host: arrow.host.clone(),
            dragged: Dragged::Arrow(arrow.namespace.clone()),
            came_from: arrow.came_from,
            stays_with_its_app: false,
        }
    }
}

impl From<&CarriedFolder> for Carried {
    fn from(folder: &CarriedFolder) -> Self {
        Self {
            host: folder.host.clone(),
            dragged: Dragged::Folder(folder.id.clone()),
            came_from: CarriedFrom::Sidebar,
            stays_with_its_app: false,
        }
    }
}
