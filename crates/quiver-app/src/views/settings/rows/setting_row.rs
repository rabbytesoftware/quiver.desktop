use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Div, FontWeight, SharedString, Window};
use quiver_state::i18n::en::settings as keys;
use quiver_state::i18n::Params;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, words, ActiveQuiver, IconButton, IconButtonLook, IconName, KeepsPlace};

use super::reset::Reset;
use crate::model::app_model;

const HEIGHT: f32 = 52.0;
const PADDING: f32 = 6.0;
const COLUMN_GAP: f32 = 16.0;
const LINE_GAP: f32 = 6.0;
const LEAST_TEXT: f32 = 96.0;
const CONTROL_GAP: f32 = 8.0;
const LABEL: f32 = 13.0;
const LABEL_LINE: f32 = 18.0;
const DESCRIPTION_GAP: f32 = 2.0;
const DESCRIPTION: f32 = 12.0;
const DESCRIPTION_LINE: f32 = 17.4;
const RESET_ROOM: f32 = 20.0;

#[derive(IntoElement)]
pub struct SettingRow {
    id: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    reset: Option<Reset>,
    controls: Vec<AnyElement>,
}

impl SettingRow {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            reset: None,
            controls: Vec::new(),
        }
    }

    pub fn described(
        mut self,
        description: impl Into<SharedString>,
    ) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn reset(
        mut self,
        is_possible: bool,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.reset = Some(Reset {
            is_possible,
            act: Rc::new(act),
        });
        self
    }

    fn labelled(
        &self,
        cx: &App,
    ) -> Div {
        let selector = format!("{}.label", self.id);
        let label = div()
            .debug_selector(move || selector)
            .min_w_0()
            .text_size(px(LABEL))
            .line_height(px(LABEL_LINE))
            .font_weight(FontWeight::SEMIBOLD)
            .child(words(self.label.clone()));
        let reset = self.reset.as_ref().map(|reset| {
            let button = || {
                div()
                    .absolute()
                    .top(px((LABEL_LINE - RESET_ROOM) / 2.0))
                    .child(self.reset_button(reset, cx))
            };
            div()
                .relative()
                .flex_none()
                .w(px(RESET_ROOM))
                .h(px(LABEL_LINE))
                .children(reset.is_possible.then(button))
        });
        div()
            .flex()
            .items_center()
            .gap(px(LINE_GAP))
            .child(label)
            .children(reset)
    }

    fn reset_button(
        &self,
        reset: &Reset,
        cx: &App,
    ) -> IconButton {
        let id: SharedString = format!("{}.reset", self.id).into();
        let setting = Params::new().with("setting", self.label.as_ref());
        let app = app_model(cx);
        let label = app.read(cx).translator.t_with(keys::ROW_RESET, &setting);
        let act = reset.act.clone();
        IconButton::new(id.clone(), IconName::ArrowCounterClockwise)
            .look(IconButtonLook::Small)
            .tooltip(tooltip(label.clone()))
            .on_click(move |_, window, cx| act(window, cx))
            .child(probe(id, Kind::Button, label, true, ""))
    }

    fn explained(
        &self,
        text: SharedString,
        cx: &App,
    ) -> Div {
        let id = format!("{}.description", self.id);
        let selector = id.clone();
        div()
            .debug_selector(move || selector)
            .relative()
            .mt(px(DESCRIPTION_GAP))
            .text_size(px(DESCRIPTION))
            .line_height(px(DESCRIPTION_LINE))
            .text_color(cx.quiver().palette.muted_foreground)
            .child(words(text.clone()))
            .child(probe(id, Kind::Text, text, true, ""))
    }
}

impl ParentElement for SettingRow {
    fn extend(
        &mut self,
        controls: impl IntoIterator<Item = AnyElement>,
    ) {
        self.controls.extend(controls);
    }
}

impl RenderOnce for SettingRow {
    fn render(
        mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let controls = std::mem::take(&mut self.controls);
        let description = self.description.take();
        let description = description.map(|text| self.explained(text, cx));
        let text = div()
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(LEAST_TEXT))
            .min_w_0()
            .child(self.labelled(cx))
            .children(description);
        let controls = div()
            .flex()
            .items_center()
            .max_w_full()
            .gap(px(CONTROL_GAP))
            .children(controls);
        let selector = format!("{}.row", self.id);
        div()
            .debug_selector(move || selector)
            .keeps_place(self.id.clone(), window, cx)
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x(px(COLUMN_GAP))
            .gap_y(px(LINE_GAP))
            .min_h(px(HEIGHT))
            .py(px(PADDING))
            .text_color(cx.quiver().palette.foreground)
            .child(text)
            .child(controls)
            .child(probe(
                format!("{}.row", self.id),
                Kind::Other,
                self.label,
                true,
                "",
            ))
    }
}
