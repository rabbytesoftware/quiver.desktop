use std::rc::Rc;

use gpui::{AnyWindowHandle, App, Entity};

use super::ClosedBy;
use crate::services::PagesGone;
use crate::window::window_care::WindowCare;

type OnClose = Rc<dyn Fn(ClosedBy, &mut App) -> Option<PagesGone>>;

#[derive(Clone)]
pub(in super::super) struct TendedWindow {
    pub window: AnyWindowHandle,
    pub care: Entity<WindowCare>,
    pub on_close: OnClose,
}
