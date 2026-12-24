//! The gallery's mutable demo state.

use gpui::{AppContext, Context, Entity, SharedString, Window};
use quiver_theme::Mode;

use crate::InputState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Actions,
    Pictures,
    Forms,
    Navigation,
    Overlays,
    Progress,
    Sidebar,
    Tiles,
}

impl Page {
    pub const ALL: [(Page, &'static str); 8] = [
        (Page::Actions, "actions"),
        (Page::Pictures, "pictures"),
        (Page::Forms, "forms"),
        (Page::Navigation, "navigation"),
        (Page::Overlays, "overlays"),
        (Page::Progress, "progress"),
        (Page::Sidebar, "sidebar"),
        (Page::Tiles, "tiles"),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(page, _)| *page == self)
            .map_or("", |(_, name)| name)
    }

    pub fn from_env() -> Page {
        let want = std::env::var("QUIVER_GALLERY_PAGE").unwrap_or_default();
        Self::ALL
            .iter()
            .find(|(_, n)| *n == want)
            .map(|(p, _)| *p)
            .unwrap_or(Page::Actions)
    }
}

pub(super) struct Gallery {
    pub mode: Mode,
    pub page: Page,
    pub text: Entity<InputState>,
    pub is_switched_on: bool,
    pub slider: f32,
    pub latency: Option<f64>,
    pub channel: SharedString,
    pub tab: usize,
    pub dialog_open: bool,
    pub sheet_open: Option<crate::SheetSide>,
    pub search: Entity<InputState>,
    pub place: usize,
    pub folder_open: bool,
    pub reached: f32,
    pub choice: usize,
}

impl Gallery {
    pub fn new(
        mode: Mode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let open = std::env::var("QUIVER_GALLERY_OPEN").unwrap_or_default();
        Self {
            mode,
            page: Page::from_env(),
            text: cx.new(|cx| InputState::new(window, cx).placeholder("Search Arrows")),
            is_switched_on: true,
            slider: 35.0,
            latency: Some(250.0),
            channel: "stable".into(),
            tab: 0,
            dialog_open: open == "dialog",
            sheet_open: (open == "sheet").then_some(crate::SheetSide::Right),
            search: cx.new(|cx| InputState::new(window, cx).placeholder("Search Arrows")),
            place: 0,
            folder_open: true,
            reached: 0.45,
            choice: 0,
        }
    }
}

/// An `on_dismiss` callback that runs `f` on the gallery and re-renders it.
pub(super) fn dismiss(
    cx: &Context<Gallery>,
    f: fn(&mut Gallery),
) -> impl Fn(&mut Window, &mut gpui::App) + 'static {
    let view = cx.entity();
    move |_, cx| {
        view.update(cx, |this, cx| {
            f(this);
            cx.notify();
        })
    }
}
