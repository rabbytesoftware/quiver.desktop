use gpui::prelude::*;
use gpui::{div, px, transparent_black, Context, FontWeight, IntoElement, SharedString};
use quiver_state::settings::SettingsTab;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::ActiveQuiver;

use crate::model::Route;
use crate::views::settings::SettingsView;

fn tab_name(tab: SettingsTab) -> &'static str {
    match tab {
        SettingsTab::General => "general",
        SettingsTab::Appearance => "appearance",
        SettingsTab::Remote => "remote",
        SettingsTab::Engine => "engine",
        SettingsTab::Developer => "developer",
    }
}

pub fn tabs_bar(
    view: &SettingsView,
    cx: &mut Context<SettingsView>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let tabs = SettingsTab::ALL.into_iter().map(|tab| {
        let selected = tab == view.tab;
        let label = view.app.read(cx).t(tab.label());
        let app = view.app.clone();
        let id = SharedString::from(format!("settings.tab.{}", tab_name(tab)));
        let selector = id.to_string();
        let state = match selected {
            true => "selected",
            false => "",
        };
        div()
            .id(id.clone())
            .debug_selector(move || selector)
            .border_1()
            .border_color(transparent_black())
            .tab_index(0)
            .focus(|tab| tab.border_color(p.tint))
            .on_any_mouse_down(|_, window, _| window.prevent_default())
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .h(px(32.))
            .px(px(10.))
            .rounded(px(8.))
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .when(selected, |d| d.bg(p.foreground).text_color(p.solid))
            .when(!selected, |d| d.text_color(p.muted_foreground))
            .on_click(move |_, _, cx| {
                app.update(cx, |app, cx| app.replace(Route::Settings { tab }, cx));
            })
            .child(label.clone())
            .child(probe(id, Kind::Tab, label, true, state))
    });
    div()
        .flex_none()
        .flex()
        .items_center()
        .h(px(45.))
        .pl(px(12.))
        .border_b_1()
        .border_color(p.line)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .p(px(2.))
                .h(px(36.))
                .rounded(px(10.))
                .bg(p.soft_strong)
                .children(tabs),
        )
}
