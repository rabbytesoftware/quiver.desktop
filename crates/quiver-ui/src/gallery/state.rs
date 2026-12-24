use gpui::{AppContext, Context, Entity, FocusHandle, ScrollHandle, SharedString, Window};
use quiver_theme::gradient::{Backing, SpaceTheme};
use quiver_theme::{Mode, Tokens};

use super::page::Page;
use super::theme::words;
use crate::style::install::install;
use crate::{InputState, PickerEvent, ThemePicker};

pub(super) struct Gallery {
    pub mode: Mode,
    pub page: Page,
    pub text: Entity<InputState>,
    pub code: Entity<InputState>,
    pub is_switched_on: bool,
    pub slider: f32,
    pub latency: Option<f64>,
    pub channel: SharedString,
    pub tab: usize,
    pub dialog_open: bool,
    pub popover_open: bool,
    pub popover_focus: FocusHandle,
    pub toast: FocusHandle,
    pub sheet_open: Option<crate::SheetSide>,
    pub search: Entity<InputState>,
    pub place: usize,
    pub folder_open: bool,
    pub folder_name: Entity<InputState>,
    pub tree_scroll: ScrollHandle,
    pub is_on_nas: bool,
    pub reached: f32,
    pub choice: usize,
    pub picker: Entity<ThemePicker>,
}

impl Gallery {
    pub fn new(
        mode: Mode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let picker =
            cx.new(|cx| ThemePicker::new(SpaceTheme::default(), Backing::Opaque, words(), cx));
        cx.subscribe(&picker, |this, _, event, cx| this.hear(event, cx))
            .detach();
        let open = std::env::var("QUIVER_GALLERY_OPEN").unwrap_or_default();
        Self {
            mode,
            page: Page::from_env(),
            code: cx.new(|cx| InputState::new(window, cx).default_value("481")),
            text: cx.new(|cx| InputState::new(window, cx).placeholder("Search Arrows")),
            is_switched_on: true,
            slider: 35.0,
            latency: Some(250.0),
            channel: "stable".into(),
            tab: 0,
            dialog_open: open == "dialog",
            popover_open: open == "popover",
            popover_focus: cx.focus_handle(),
            toast: cx.focus_handle().tab_stop(true),
            sheet_open: (open == "sheet").then_some(crate::SheetSide::Right),
            search: cx.new(|cx| InputState::new(window, cx).placeholder("Search Arrows")),
            place: 0,
            folder_open: true,
            folder_name: cx.new(|cx| InputState::new(window, cx).default_value("Renamed")),
            tree_scroll: ScrollHandle::new(),
            is_on_nas: false,
            reached: 0.45,
            choice: 0,
            picker,
        }
    }

    fn hear(
        &mut self,
        event: &PickerEvent,
        cx: &mut Context<Self>,
    ) {
        if let PickerEvent::Scheme(Some(mode)) = event {
            self.wear(*mode, cx);
        }
        cx.notify();
    }

    pub fn wear(
        &mut self,
        mode: Mode,
        cx: &mut Context<Self>,
    ) {
        self.mode = mode;
        install(
            cx,
            mode,
            Backing::Opaque,
            &Tokens::neutral(mode, Backing::Opaque),
        );
        cx.refresh_windows();
    }
}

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
