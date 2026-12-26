use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, FontWeight, IntoElement, SharedString, Window};
use quiver_platform::window::ARROW_WINDOW;
use quiver_state::arrow_details::state_label;
use quiver_state::domain::ArrowEntry;
use quiver_state::i18n::en::arrowapp;
use quiver_state::namespace::bare_namespace;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    words, ActiveQuiver, Badge, Button, ButtonSize, ButtonTone, CutText, Icon, IconName,
    KeepsPlace, Palette,
};

use crate::bridge::observe_store;
use crate::model::AppModel;
use crate::views::arrow_page::icon_of;
use crate::window::{bring_main_forward, close_window, ClosedBy};

const HEADER: &str = "arrow-window.header";
const GAP: f32 = 12.0;
const EDGE: f32 = 14.0;
const PAST_THE_WINDOW_BUTTONS: f32 = 82.0;
const NAME_TEXT: f32 = 13.0;
const VERSION_TEXT: f32 = 11.0;
const STOP_ICON: f32 = 12.0;

pub(super) struct WindowHeader {
    app: Entity<AppModel>,
    arrow: String,
}

fn window_id(arrow: &str) -> String {
    format!("arrow-window.{}", bare_namespace(arrow))
}

fn details_id(arrow: &str) -> String {
    format!("arrow-window.{}.details", bare_namespace(arrow))
}

fn state_id(arrow: &str) -> String {
    format!("arrow-window.{}.state", bare_namespace(arrow))
}

fn stop_id(arrow: &str) -> String {
    format!("arrow-window.{}.stop", bare_namespace(arrow))
}

fn left_edge() -> f32 {
    match ARROW_WINDOW.overlay_titlebar() {
        true => PAST_THE_WINDOW_BUTTONS,
        false => EDGE,
    }
}

fn name(entry: &ArrowEntry) -> impl IntoElement {
    div()
        .min_w_0()
        .text_size(px(NAME_TEXT))
        .font_weight(FontWeight::BOLD)
        .child(CutText::new(entry.name.clone()))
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
        .child(words(entry.version.clone()))
}

fn button(
    id: String,
    label: String,
    button: Button,
) -> impl IntoElement {
    div()
        .relative()
        .flex_none()
        .debug_selector(|| id.clone())
        .child(button)
        .child(probe(id, Kind::Button, label, true, ""))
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

    fn state(
        &self,
        entry: &ArrowEntry,
        cx: &App,
    ) -> impl IntoElement {
        let label = self.app.read(cx).t(state_label(entry.state));
        let reported = probe(state_id(&self.arrow), Kind::Text, label.clone(), true, "");
        div()
            .relative()
            .flex_none()
            .child(Badge::new(label))
            .child(reported)
    }

    fn details(
        &self,
        cx: &App,
    ) -> impl IntoElement {
        let (app, arrow) = (self.app.clone(), self.arrow.clone());
        let label = self.app.read(cx).t(arrowapp::DETAILS);
        let id = details_id(&self.arrow);
        let details = Button::new(SharedString::from(id.clone()))
            .size(ButtonSize::Small)
            .label(label.clone())
            .on_click(move |_, _, cx| {
                app.update(cx, |model, cx| model.open_arrow(&arrow, None, cx));
                bring_main_forward(cx);
            });
        button(id, label, details)
    }

    fn stop(
        &self,
        cx: &App,
    ) -> impl IntoElement {
        let label = self.app.read(cx).t(arrowapp::STOP);
        let ink = cx.quiver().palette.destructive;
        let id = stop_id(&self.arrow);
        let stop = Button::new(SharedString::from(id.clone()))
            .size(ButtonSize::Small)
            .tone(ButtonTone::Destructive)
            .child(Icon::new(IconName::X).size(STOP_ICON).color(ink))
            .label(label.clone())
            .on_click(|_, window, cx| close_window(window, ClosedBy::Person, cx));
        button(id, label, stop)
    }
}

impl Render for WindowHeader {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let entry = self.entry(cx);
        let id = window_id(&self.arrow);
        let reported = probe(id, Kind::Screen, entry.name.clone(), true, "");
        div()
            .relative()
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
            .child(icon_of(&entry.name, &entry.namespace, entry.icon.as_ref()))
            .child(name(&entry))
            .child(self.state(&entry, cx))
            .child(version(&entry, &palette))
            .child(div().flex_1())
            .child(self.details(cx))
            .child(self.stop(cx))
            .child(reported)
            .keeps_place(HEADER, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_ui::CameFrom;

    use super::*;
    use crate::shell::testing::tap;
    use crate::views::starting::testing::{core_app, GAME};
    use crate::window::testing::rooted;

    #[gpui::test]
    async fn tab_from_the_place_of_the_header_goes_on_to_its_first_control(
        cx: &mut TestAppContext
    ) {
        let (app, _core) = core_app(cx).await;
        let (_, cx) = rooted(cx, |_, cx| WindowHeader::new(app, GAME.into(), cx));
        cx.update(|window, _| {
            window.activate_window();
            window.focus_next();
        });
        cx.run_until_parked();
        let details = cx.update(|window, cx| window.focused(cx));
        let place = cx.update(|window, cx| CameFrom::now(window, cx)?.place(cx));
        let place = place.expect("the header is a place");
        cx.update(|window, _| {
            window.focus_next();
            window.focus(&place);
        });
        tap("enter", cx);
        assert!(cx.update(|window, _| place.is_focused(window)));
        tap("tab", cx);
        assert_eq!(cx.update(|window, cx| window.focused(cx)), details);
    }
}
