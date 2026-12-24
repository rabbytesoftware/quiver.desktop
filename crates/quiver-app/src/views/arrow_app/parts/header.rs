//! The 44px header: icon, name, status, version, then Reload, Details, the actions menu and Stop.

use gpui::prelude::*;
use gpui::{div, px, Context, FontWeight, IntoElement};
use quiver_state::arrow_app::{build_pane_header, PaneMenuItem};
use quiver_state::i18n::en::arrowapp;
use quiver_state::queries::mutations::{Mutations, Variables};
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    open_menu, ActiveQuiver, ArrowIcon, Button, ButtonSize, ButtonTone, FlickerSpinner, Icon,
    IconButton, IconName, MenuLine,
};

use crate::bridge::spawn_detached;
use crate::views::arrow_app::ArrowAppView;

fn menu(
    view: &ArrowAppView,
    items: &[PaneMenuItem],
    cx: &Context<ArrowAppView>,
) -> impl IntoElement {
    let trigger = IconButton::new("arrow-app-menu", IconName::DotsThree);
    let lines: Vec<MenuLine> = items
        .iter()
        .map(|item| MenuLine::item(view.app.read(cx).t(item.label())))
        .collect();
    let this = cx.entity();
    let trigger = trigger.on_click(move |_, window, cx| {
        let this = this.clone();
        let open = move |_: usize, _: &mut gpui::Window, cx: &mut gpui::App| {
            this.update(cx, |view, cx| view.open_details(cx));
        };
        open_menu(lines.clone(), open, window, cx);
    });
    div()
        .relative()
        .child(trigger)
        .child(probe("arrow-app.menu", Kind::Button, "menu", true, ""))
}

fn action(
    id: &'static str,
    probe_id: &'static str,
    label: String,
    tone: ButtonTone,
    glyph: Option<IconName>,
    cx: &Context<ArrowAppView>,
    on_click: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    div()
        .relative()
        .child(
            Button::new(id)
                .tone(tone)
                .size(ButtonSize::Small)
                .when_some(glyph, |b, g| {
                    b.child(Icon::new(g).size(13.).color(p.foreground))
                })
                .label(label.clone())
                .on_click(move |_, window, cx| on_click(window, cx)),
        )
        .child(probe(probe_id, Kind::Button, label, true, ""))
}

/// Below this much room (the window less its sidebar) the header drops the version, so its four controls
/// still fit: at 800 px beside a 320 px sidebar they overran the edge by 17 px.
pub const HEADER_COMPACT_BELOW: f32 = 600.;

pub fn header(
    view: &mut ArrowAppView,
    compact: bool,
    cx: &mut Context<ArrowAppView>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    let entry = view.app.read(cx).services.arrows.entry(&view.namespace);
    let pane = build_pane_header(&view.namespace, entry.as_ref(), true, true);
    let initial: gpui::SharedString = pane
        .name
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "?".into())
        .into();
    let (running, starting) = {
        let m = view.app.read(cx);
        (m.t(arrowapp::RUNNING), m.t(arrowapp::STARTING))
    };
    let (reload, details, stop) = {
        let m = view.app.read(cx);
        (
            m.t(arrowapp::RELOAD),
            m.t(arrowapp::DETAILS),
            m.t(arrowapp::STOP),
        )
    };
    let status = if pane.ready { running } else { starting };
    let version = entry
        .as_ref()
        .map(|a| a.version.clone())
        .unwrap_or_default();

    let (app, ns) = (view.app.clone(), view.namespace.clone());
    let reload_btn = {
        let this = cx.entity();
        action(
            "arrow-app-reload",
            "arrow-app.reload",
            reload,
            ButtonTone::Plain,
            None,
            cx,
            move |_, cx| this.update(cx, |v, cx| v.reload(cx)),
        )
    };
    let details_btn = {
        let this = cx.entity();
        action(
            "arrow-app-details",
            "arrow-app.details",
            details,
            ButtonTone::Plain,
            None,
            cx,
            move |_, cx| this.update(cx, |v, cx| v.open_details(cx)),
        )
    };
    let stop_btn = {
        let (app, ns) = (app.clone(), ns.clone());
        action(
            "arrow-app-stop",
            "arrow-app.stop",
            stop,
            ButtonTone::Destructive,
            Some(IconName::X),
            cx,
            move |_, cx| {
                let m = app.read(cx);
                m.services.arrow_windows.stop(&ns);
                if m.demo {
                    return;
                }
                let mutations = Mutations::new(m.services.api.clone(), m.services.queries.clone());
                let ns = ns.clone();
                spawn_detached(m.handle(), async move {
                    if let Err(err) = mutations.stop(&ns, &Variables::new()).await {
                        log::warn!("stopping {ns} failed: {err}");
                    }
                });
            },
        )
    };
    div()
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(12.))
        .h(px(44.))
        .px(px(16.))
        .border_b_1()
        .border_color(p.line)
        .child(
            div().relative().flex_none().size(px(24.)).child(
                ArrowIcon::new(
                    initial,
                    f32::from(quiver_state::tile::hue_for(&view.namespace)),
                )
                .size(24.),
            ),
        )
        .child(
            div()
                .min_w_0()
                .text_size(px(14.))
                .line_height(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(pane.name.clone()),
        )
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(18.))
                .px(px(6.))
                .rounded(px(5.))
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .when(pane.ready, |d| d.bg(p.foreground).text_color(p.solid))
                .when(!pane.ready, |d| {
                    d.bg(p.soft_strong).text_color(p.muted_foreground)
                })
                .when(!pane.ready, |d| {
                    d.child(
                        FlickerSpinner::new("arrow-app-starting")
                            .size(10.)
                            .color(p.muted_foreground),
                    )
                })
                .child(status.clone())
                .child(probe(
                    "arrow-app.status",
                    Kind::Text,
                    status,
                    true,
                    if pane.ready { "ready" } else { "starting" },
                )),
        )
        .when(!compact, |d| {
            d.child(
                div()
                    .flex_none()
                    .font_family(FontFamily::Mono.family())
                    .text_size(px(12.))
                    .text_color(p.muted_foreground)
                    .child(version),
            )
        })
        .child(div().flex_1().min_w_0())
        .child(reload_btn)
        .child(details_btn)
        .child(menu(view, &pane.menu, cx))
        .child(stop_btn)
}
