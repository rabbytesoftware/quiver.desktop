use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, FontWeight, IntoElement, Window};
use quiver_platform::window::ARROW_WINDOW;
use quiver_state::domain::ArrowEntry;
use quiver_state::namespace::bare_namespace;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, CutText};

use crate::bridge::observe_store;
use crate::model::AppModel;
use crate::views::arrow_page::icon_of;

const GAP: f32 = 12.0;
const EDGE: f32 = 14.0;
const PAST_THE_WINDOW_BUTTONS: f32 = 82.0;
const NAME_TEXT: f32 = 13.0;

pub(super) struct WindowHeader {
    app: Entity<AppModel>,
    arrow: String,
}

fn window_id(arrow: &str) -> String {
    format!("arrow-window.{}", bare_namespace(arrow))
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
}

impl Render for WindowHeader {
    fn render(
        &mut self,
        _: &mut Window,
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
            .child(reported)
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::views::starting::testing::{core_app, GAME};
    use crate::window::testing::rooted;

    #[gpui::test]
    async fn the_bar_has_nothing_that_takes_the_keyboard(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        let (_, cx) = rooted(cx, |_, cx| WindowHeader::new(app, GAME.into(), cx));
        cx.update(|window, _| {
            window.activate_window();
            window.focus_next();
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|window, cx| window.focused(cx)), None);
    }
}
