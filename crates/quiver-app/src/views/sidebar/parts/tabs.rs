use gpui::prelude::*;
use gpui::{div, px, transparent_black, Context, FontWeight, IntoElement};
use quiver_state::settings::SettingsTab;
use quiver_state::sidebar::{active_destination, Destination, DESTINATIONS};
use quiver_theme::Tokens;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, ActiveQuiver, Icon, IconName, TipExt};

use super::super::Sidebar;
use crate::model::Route;

fn glyph(
    destination: Destination,
    active: bool,
) -> IconName {
    match (destination, active) {
        (Destination::Home, false) => IconName::Compass,
        (Destination::Home, true) => IconName::CompassFill,
        (Destination::Remote, false) => IconName::HardDrives,
        (Destination::Remote, true) => IconName::HardDrives,
    }
}

fn route(destination: Destination) -> Route {
    match destination {
        Destination::Home => Route::Home,
        Destination::Remote => Route::Settings {
            tab: SettingsTab::Remote,
        },
    }
}

fn tab_id(destination: Destination) -> &'static str {
    match destination {
        Destination::Home => "sidebar.tab.home",
        Destination::Remote => "sidebar.tab.remote",
    }
}

pub fn tabs(
    sidebar: &Sidebar,
    cx: &mut Context<Sidebar>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let app = sidebar.app.clone();
    let active = active_destination(&app.read(cx).route().path());
    let tabs = DESTINATIONS.map(|destination| {
        let is_active = active == Some(destination);
        let label = app.read(cx).t(destination.label());
        let color = if is_active {
            p.solid
        } else {
            p.sidebar_foreground.opacity(Tokens::RESTING_TAB_INK)
        };
        let app = app.clone();
        let mut tab = div()
            .id(tab_id(destination))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .h(px(32.))
            .rounded(px(8.))
            .flex_basis(px(0.))
            .flex_grow()
            .flex_shrink()
            .cursor_pointer()
            .text_color(color)
            .border_1()
            .border_color(transparent_black())
            .tab_index(0)
            .focus(|tab| tab.border_color(p.tint))
            .on_any_mouse_down(|_, window, _| window.prevent_default())
            .debug_selector(move || tab_id(destination).into())
            .on_click(move |_, _, cx| {
                app.update(cx, |m, cx| m.navigate(route(destination), cx));
            })
            .child(
                Icon::new(glyph(destination, is_active))
                    .size(14.)
                    .color(color),
            )
            .child(probe(
                tab_id(destination),
                Kind::Tab,
                label.clone(),
                true,
                if is_active { "selected" } else { "" },
            ));
        if is_active {
            tab = tab.flex_none().px(px(12.)).bg(p.foreground).child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(label),
            );
        } else {
            tab = tab
                .tip(tooltip(label))
                .hover(|s| s.text_color(p.sidebar_muted_foreground));
        }
        tab
    });
    div().flex_none().px(px(8.)).pb(px(6.)).child(
        div()
            .flex()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(8.))
            .bg(p.sidebar_soft)
            .children(tabs),
    )
}
