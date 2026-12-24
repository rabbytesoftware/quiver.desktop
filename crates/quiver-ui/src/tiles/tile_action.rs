use std::rc::Rc;

use gpui::{App, ClickEvent, SharedString, Window};

use crate::style::pressable::ClickFn;

pub struct TileAction {
    pub(crate) label: SharedString,
    pub(crate) on_click: ClickFn,
}

impl TileAction {
    pub fn new(
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            on_click: Rc::new(on_click),
        }
    }
}
