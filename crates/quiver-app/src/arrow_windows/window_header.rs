use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, FontWeight, IntoElement, SharedString, Window};
use quiver_platform::window::ARROW_WINDOW;
use quiver_state::arrow_details::{compute_status, RunState};
use quiver_state::domain::ArrowEntry;
use quiver_state::i18n::en::arrowapp;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{hue_for, initial_of};
use quiver_theme::FontFamily;
use quiver_ui::{
    ActiveQuiver, ArrowIcon, Badge, Button, ButtonSize, ButtonTone, Icon, IconName, Palette,
};

use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::window::{bring_main_forward, close_window, ClosedBy};

const GAP: f32 = 12.0;
const EDGE: f32 = 14.0;
const PAST_THE_WINDOW_BUTTONS: f32 = 82.0;
const NAME_TEXT: f32 = 13.0;
const VERSION_TEXT: f32 = 11.0;
const STOP_ICON: f32 = 12.0;
pub(super) const DETAILS: &str = "arrow-window.details";
pub(super) const STOP: &str = "arrow-window.stop";

pub(super) struct WindowHeader {
    app: Entity<AppModel>,
    arrow: String,
}

fn left_edge() -> f32 {
    match ARROW_WINDOW.overlay_titlebar() {
        true => PAST_THE_WINDOW_BUTTONS,
        false => EDGE,
    }
}

fn icon(entry: &ArrowEntry) -> ArrowIcon {
    let picture = entry.icon.clone().map(SharedString::from);
    ArrowIcon::new(
        initial_of(&entry.name),
        f32::from(hue_for(&entry.namespace)),
    )
    .picture(picture)
}

fn name(entry: &ArrowEntry) -> impl IntoElement {
    div()
        .min_w_0()
        .truncate()
        .text_size(px(NAME_TEXT))
        .font_weight(FontWeight::BOLD)
        .child(entry.name.clone())
}

fn version(
    entry: &ArrowEntry,
    palette: &Palette,
) -> impl IntoElement {
    div()
        .flex_none()
        .font_family(FontFamily::Mono.family())
        .text_size(px(VERSION_TEXT))
        .text_color(palette.muted_foreground)
        .child(entry.version.clone())
}

fn button(
    id: &'static str,
    button: Button,
) -> impl IntoElement {
    div()
        .flex_none()
        .debug_selector(move || id.into())
        .child(button)
}

impl WindowHeader {
    pub fn new(
        app: Entity<AppModel>,
        arrow: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let arrows = app.read(cx).services.arrows.clone();
        observe_store(cx, arrows.store());
        Self { app, arrow }
    }

    fn entry(
        &self,
        cx: &App,
    ) -> ArrowEntry {
        let arrows = &self.app.read(cx).services.arrows;
        arrows.entry(&self.arrow).unwrap_or_else(|| ArrowEntry {
            namespace: self.arrow.clone(),
            name: arrows.name_of(&self.arrow),
            ..ArrowEntry::default()
        })
    }

    fn details(
        &self,
        cx: &App,
    ) -> impl IntoElement {
        let (app, route) = (self.app.clone(), Route::arrow(bare_namespace(&self.arrow)));
        let label = self.app.read(cx).t(arrowapp::DETAILS);
        let details = Button::new(DETAILS)
            .size(ButtonSize::Small)
            .label(label)
            .on_click(move |_, _, cx| {
                app.update(cx, |model, cx| model.navigate(route.clone(), cx));
                bring_main_forward(cx);
            });
        button(DETAILS, details)
    }

    fn stop(
        &self,
        cx: &App,
    ) -> impl IntoElement {
        let label = self.app.read(cx).t(arrowapp::STOP);
        let ink = cx.quiver().palette.destructive;
        let stop = Button::new(STOP)
            .size(ButtonSize::Small)
            .tone(ButtonTone::Destructive)
            .child(Icon::new(IconName::X).size(STOP_ICON).color(ink))
            .label(label)
            .on_click(|_, window, cx| close_window(window, ClosedBy::Person, cx));
        button(STOP, stop)
    }
}

impl Render for WindowHeader {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let entry = self.entry(cx);
        let status = compute_status(RunState::from(entry.state), true, false);
        div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(GAP))
            .pl(px(left_edge()))
            .pr(px(EDGE))
            .bg(palette.ground)
            .border_b_1()
            .border_color(palette.line)
            .text_color(palette.foreground)
            .font_family(FontFamily::Sans.family())
            .child(icon(&entry))
            .child(name(&entry))
            .child(Badge::new(self.app.read(cx).t(status.label)))
            .child(version(&entry, &palette))
            .child(div().flex_1())
            .child(self.details(cx))
            .child(self.stop(cx))
    }
}
