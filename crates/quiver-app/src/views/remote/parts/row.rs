//! One connection (RemoteAfter): icon, name and caption, a plain-text label, a plain-text status and the
//! actions menu. Local gets no menu while it is the active connection.

use gpui::prelude::*;
use gpui::{div, hsla, linear_color_stop, linear_gradient, px, Context, FontWeight, IntoElement};
use quiver_state::domain::ConnectionStatus;
use quiver_state::i18n::en::{design, remote, screens};
use quiver_state::remote::ConnectionRowView;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    open_menu, ActiveQuiver, Button, ButtonSize, Icon, IconButton, IconName, MenuLine, Tag,
    TagTone, TrackedText,
};

use super::confirm_modals::{open_remove, open_rename};
use crate::views::remote::RemoteView;

/// A stable hue per connection, like the arrow tiles' colour.
fn hue(id: &str) -> f32 {
    let sum: u32 = id.bytes().map(u32::from).sum();
    (sum * 37 % 360) as f32 / 360.0
}

fn status_text(
    row: &ConnectionRowView,
    view: &RemoteView,
    cx: &Context<RemoteView>,
) -> String {
    let m = view.app.read(cx);
    match row.status {
        None => m.t(design::REMOTE_NOT_CONNECTED),
        Some(ConnectionStatus::Ready) => m.t(remote::STATUS_READY),
        Some(ConnectionStatus::Starting) => m.t(remote::STATUS_STARTING),
        Some(ConnectionStatus::Disconnected) => m.t(remote::STATUS_DISCONNECTED),
    }
}

fn actions_menu(
    row: &ConnectionRowView,
    view: &RemoteView,
    cx: &mut Context<RemoteView>,
) -> impl IntoElement {
    let m = view.app.read(cx);
    let (switch, rename, remove_label, more) = (
        m.t(remote::MENU_SWITCH),
        m.t(remote::MENU_RENAME),
        m.t(remote::MENU_REMOVE),
        m.t(remote::MENU_MORE),
    );
    let this = cx.entity();
    let (id, name) = (row.id.clone(), row.name.clone());
    let (show_connect, is_remote, is_active) = (row.show_connect, row.is_remote, row.is_active);
    let mut lines = Vec::new();
    if show_connect {
        lines.push(MenuLine::item(switch));
    }
    if is_remote {
        lines.extend([MenuLine::item(rename), MenuLine::item(remove_label)]);
    }
    let clicked = id.clone();
    let first_remote = usize::from(show_connect);
    let trigger = IconButton::new(
        gpui::SharedString::from(format!("remote-menu-{id}")),
        IconName::DotsThree,
    )
    .on_click(move |_, window, cx| {
        let (this, id, name) = (this.clone(), clicked.clone(), name.clone());
        let pick = move |index: usize, window: &mut gpui::Window, cx: &mut gpui::App| {
            if index < first_remote {
                this.update(cx, |view, cx| view.connect(id, name, cx));
                return;
            }
            if index == first_remote {
                open_rename(this, id, name, window, cx);
                return;
            }
            open_remove(this, id, name, is_active, cx);
        };
        open_menu(lines.clone(), pick, window, cx);
    });
    div().relative().child(trigger).child(probe(
        format!("remote.row.{id}.menu"),
        Kind::Button,
        more,
        true,
        "",
    ))
}

pub fn connection_row(
    view: &RemoteView,
    row: &ConnectionRowView,
    last: bool,
    cx: &mut Context<RemoteView>,
) -> impl IntoElement {
    let p = cx.quiver().palette;
    // Board RemoteAfter: this device is always the blue square (hsl 200); a remote keeps its stable hue.
    let h = if row.is_local {
        200. / 360.
    } else {
        hue(&row.id)
    };
    let tint = |s, l| hsla(h, s, l, 1.);
    let caption = if row.is_local {
        view.app.read(cx).t(screens::REMOTE_LOCAL_CAPTION)
    } else {
        row.subtitle.clone().unwrap_or_default()
    };
    let label = view.app.read(cx).t(if row.is_local {
        design::REMOTE_THIS_DEVICE
    } else {
        design::REMOTE_REMOTE
    });
    let status = status_text(row, view, cx);
    let disconnected = row.status == Some(ConnectionStatus::Disconnected);
    let (reason, retry_label, local_label) = {
        let m = view.app.read(cx);
        (
            m.t(remote::STATUS_DISCONNECTED_REASON),
            m.t(remote::ACTION_RETRY),
            m.t(remote::ACTION_SWITCH_TO_LOCAL),
        )
    };
    let local_name = view
        .app
        .read(cx)
        .services
        .connections
        .snapshot()
        .connections
        .iter()
        .find(|c| c.id == "local")
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let this = cx.entity();
    let status_cell = if disconnected {
        let (retry_this, retry_id, retry_name) = (this.clone(), row.id.clone(), row.name.clone());
        let local_this = this;
        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(6.))
            .child(Tag::new(status.clone()).tone(TagTone::Negative))
            .child(
                Button::new(gpui::SharedString::from(format!("remote-retry-{}", row.id)))
                    .size(ButtonSize::Small)
                    .label(retry_label)
                    .on_click(move |_, _, cx| {
                        let (id, name) = (retry_id.clone(), retry_name.clone());
                        retry_this.update(cx, |v, cx| v.connect(id, name, cx))
                    }),
            )
            .when(row.is_remote, |d| {
                d.child(
                    Button::new(gpui::SharedString::from(format!(
                        "remote-to-local-{}",
                        row.id
                    )))
                    .size(ButtonSize::Small)
                    .label(local_label)
                    .on_click(move |_, _, cx| {
                        let name = local_name.clone();
                        local_this.update(cx, |v, cx| v.connect("local".into(), name, cx))
                    }),
                )
            })
            .into_any_element()
    } else {
        div()
            .flex_none()
            .w(px(104.))
            .text_right()
            .text_size(px(12.))
            .text_color(p.muted_foreground)
            .child(status.clone())
            .into_any_element()
    };
    let menu = (row.show_menu_button).then(|| actions_menu(row, view, cx));
    div()
        .relative()
        .flex()
        .items_center()
        .gap(px(16.))
        .py(px(12.))
        .when(!last, |d| d.border_b_1().border_color(p.line))
        .child(
            div()
                .flex_none()
                .size(px(28.))
                .rounded(px(7.))
                .flex()
                .items_center()
                .justify_center()
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(tint(0.48, 0.50), 0.),
                    linear_color_stop(tint(0.52, 0.35), 1.),
                ))
                .child(
                    Icon::new(if row.is_local {
                        IconName::Desktop
                    } else {
                        IconName::Globe
                    })
                    .size(14.)
                    .color(gpui::white()),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    TrackedText::new(row.name.clone(), 14., 18., -0.1, p.foreground)
                        .weight(FontWeight::MEDIUM),
                )
                .child(
                    div()
                        .text_size(px(if row.is_local { 12. } else { 11.5 }))
                        .line_height(px(15.))
                        .text_color(p.muted_foreground)
                        .when(row.is_remote, |d| d.font_family(FontFamily::Mono.family()))
                        .truncate()
                        .child(caption),
                )
                .when(disconnected, |d| {
                    d.child(
                        div()
                            .mt(px(2.))
                            .text_size(px(11.))
                            .line_height(px(17.))
                            .text_color(p.destructive)
                            .child(reason),
                    )
                }),
        )
        .child(
            div().flex_none().w(px(96.)).child(
                // Board RemoteAfter: 600 10.5px, letter-spacing .6px.
                TrackedText::new(
                    label.to_uppercase(),
                    10.5,
                    10.5 * 1.618,
                    0.6,
                    p.muted_foreground,
                )
                .weight(FontWeight::SEMIBOLD),
            ),
        )
        .child(status_cell)
        .child(div().flex_none().w(px(28.)).children(menu))
        .child(probe(
            format!("remote.row.{}", row.id),
            Kind::Other,
            row.name.clone(),
            true,
            if row.is_active {
                format!("selected {status}")
            } else {
                status
            },
        ))
}
