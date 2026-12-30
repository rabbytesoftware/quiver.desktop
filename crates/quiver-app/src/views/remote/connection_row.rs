use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Div, FontWeight, Hsla, SharedString, Window};
use quiver_state::i18n::en::remote as keys;
use quiver_state::remote::{HostCommand, HostRow, HostStanding};
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    words, ActiveQuiver, Button, ButtonTone, CutText, Icon, IconName, MenuPlace, Tag, TagTone,
};

use super::RemoteView;
use crate::views::menus::AsksForMenu;
use crate::views::settings::rows::action_button;
use crate::views::sidebar::icon_of;

const HEIGHT: f32 = 44.0;
const PADDING: f32 = 10.0;
const COLUMN_GAP: f32 = 12.0;
const LINE_GAP: f32 = 6.0;
const LEAST_TEXT: f32 = 140.0;
const TEXT_GAP: f32 = 2.0;
const NAME_GAP: f32 = 8.0;
const ICON: f32 = 18.0;
const NAME: f32 = 13.0;
const ADDRESS: f32 = 12.0;
const ADDRESS_LINE: f32 = 16.0;
const UNREACHABLE: f32 = 0.6;

impl RemoteView {
    pub(super) fn connection_row(
        &self,
        host: &HostRow,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id: SharedString = format!("remote.row.{}", host.id).into();
        let standing = self.app.read(cx).t(host.standing.label());
        let report = probe(id.clone(), Kind::Other, host.name.clone(), true, standing);
        let selector = id.to_string();
        let row = div()
            .id(id)
            .debug_selector(move || selector)
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap_x(px(COLUMN_GAP))
            .gap_y(px(LINE_GAP))
            .min_h(px(HEIGHT))
            .py(px(PADDING))
            .child(self.face(host, cx))
            .child(self.buttons(host, cx))
            .child(report);
        if host.commands().is_empty() {
            return row.into_any_element();
        }
        let (view, host) = (cx.entity(), host.clone());
        let open = move |place: MenuPlace, window: &mut Window, cx: &mut App| {
            view.update(cx, |view, cx| {
                view.open_host_menu(&host, place, window, cx);
            });
        };
        row.on_menu(open).into_any_element()
    }

    fn face(
        &self,
        host: &HostRow,
        cx: &App,
    ) -> Div {
        let ink = ink_of(host.standing, cx);
        let icon = Icon::new(icon_of(host.kind)).size(ICON).color(ink);
        let is_away = host.standing == HostStanding::Unreachable;
        div()
            .flex()
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(LEAST_TEXT))
            .min_w_0()
            .items_center()
            .gap(px(COLUMN_GAP))
            .when(is_away, |face| face.opacity(UNREACHABLE))
            .child(icon)
            .child(self.words(host, cx))
    }

    fn words(
        &self,
        host: &HostRow,
        cx: &App,
    ) -> Div {
        let model = self.app.read(cx);
        let palette = cx.quiver().palette;
        let name = div()
            .max_w_full()
            .text_size(px(NAME))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(palette.foreground)
            .child(CutText::new(host.name.clone()));
        let standing = Tag::new(model.t(host.standing.label())).tone(tone_of(host.standing));
        let first = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(NAME_GAP))
            .child(name)
            .child(standing);
        let address = host.address.clone();
        let address = address.unwrap_or_else(|| model.t(keys::LOCAL_SUBTITLE));
        let address = div()
            .font_family(FontFamily::Mono.family())
            .text_size(px(ADDRESS))
            .line_height(px(ADDRESS_LINE))
            .text_color(palette.muted_foreground)
            .child(CutText::new(address));
        let problem = host.problem.as_ref().map(|problem| {
            div()
                .text_size(px(ADDRESS))
                .text_color(palette.destructive)
                .child(words(problem.text(&model.translator)))
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(TEXT_GAP))
            .child(first)
            .child(address)
            .children(problem)
    }

    fn buttons(
        &self,
        host: &HostRow,
        cx: &Context<Self>,
    ) -> Div {
        let switch = host.can_switch().then(|| {
            let (icon, label) = (IconName::ArrowRight, keys::ACTION_SWITCH);
            self.button(host, HostCommand::SwitchTo, "switch", icon, label, cx)
        });
        let remove = host.is_remote().then(|| {
            let (icon, label) = (IconName::Trash, keys::ACTION_REMOVE);
            self.button(host, HostCommand::Remove, "remove", icon, label, cx)
                .tone(ButtonTone::Destructive)
        });
        div()
            .flex()
            .items_center()
            .gap(px(COLUMN_GAP))
            .children(switch)
            .children(remove)
    }

    fn button(
        &self,
        host: &HostRow,
        command: HostCommand,
        part: &str,
        icon: IconName,
        label: quiver_state::i18n::Key,
        cx: &Context<Self>,
    ) -> Button {
        let id = format!("remote.row.{}.{part}", host.id);
        let label = self.app.read(cx).t(label);
        let (view, host) = (cx.entity(), host.clone());
        action_button(id, icon, label, true, move |window, cx| {
            view.update(cx, |view, cx| view.carry_out(&host, command, window, cx));
        })
    }
}

fn ink_of(
    standing: HostStanding,
    cx: &App,
) -> Hsla {
    let palette = cx.quiver().palette;
    match standing {
        HostStanding::Connected => palette.positive,
        HostStanding::Unreachable => palette.negative,
        HostStanding::Connecting | HostStanding::NotConnected => palette.muted_foreground,
    }
}

fn tone_of(standing: HostStanding) -> TagTone {
    match standing {
        HostStanding::Connected => TagTone::Positive,
        HostStanding::Unreachable => TagTone::Negative,
        HostStanding::Connecting | HostStanding::NotConnected => TagTone::Muted,
    }
}
