mod aiming;
mod carried;
mod carried_folder;
mod carried_folder_row;
mod dropping;
mod ending;
mod held;
mod leaving;
mod row_place;
mod row_places;
mod rows;
#[cfg(test)]
mod tests;

use gpui::{AnyWindowHandle, Context, MouseButton, Pixels, Point, Subscription, Window};
use quiver_state::library::placement::Dragged;
use quiver_state::sidebar::DropMark;

use self::held::Held;
use self::row_places::RowPlaces;
use super::super::Sidebar;
use crate::views::carried_arrow::{CarriedFrom, LeftOnPage};

pub(in crate::views::sidebar) use self::carried::Carried;
pub(in crate::views::sidebar) use self::carried_folder::CarriedFolder;
pub(in crate::views::sidebar) use self::carried_folder_row::CarriedFolderRow;
pub(in crate::views::sidebar) use self::ending::end_listener;

pub(in crate::views::sidebar) struct Drag {
    held: Option<Held>,
    pressed_at: Point<Pixels>,
    ended_with: Option<MouseButton>,
    mark: Option<DropMark>,
    places: RowPlaces,
    has_new_rows: bool,
    pressed_times: usize,
    left: LeftOnPage,
    window: AnyWindowHandle,
    _escape: Subscription,
}

impl Drag {
    pub fn new(
        window: &Window,
        cx: &mut Context<Sidebar>,
    ) -> Self {
        Self {
            held: None,
            pressed_at: Point::default(),
            ended_with: None,
            mark: None,
            places: RowPlaces::default(),
            has_new_rows: false,
            pressed_times: 0,
            left: LeftOnPage::default(),
            window: window.window_handle(),
            _escape: ending::escape_listener(cx),
        }
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    fn is_lifted(
        &self,
        row: &Dragged,
    ) -> bool {
        self.held.as_ref().is_some_and(|held| {
            let is_a_row = held.carried.came_from == CarriedFrom::Sidebar;
            held.is_lifted && is_a_row && &held.carried.dragged == row
        })
    }
}
