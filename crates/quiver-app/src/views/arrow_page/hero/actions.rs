use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Div, SharedString};
use quiver_state::arrow_details::banner::{Action, ActionRow, ProgressBlock as Progress};
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::first_launch::CardPointer;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, BannerRole, Button, IconButton, IconButtonLook, IconName, ProgressBlock};

use super::job_buttons::job_buttons;
use super::more_menu::more_menu;
use super::preview::{preview, INFO};
use crate::views::arrow_page::ArrowPageView;
use crate::views::banner_controls::{action_icon, BannerControls};

const AROUND_THE_INSTALL: &str = "arrow.first-install";
const PROGRESS: &str = "arrow.progress";
const INFO_WIDTH: f32 = 44.0;

pub(super) fn id_of(action: &Action) -> SharedString {
    format!("arrow.action.{}", action.id()).into()
}

fn role_of(action: &Action) -> BannerRole {
    match action {
        Action::Stop => BannerRole::Stop,
        _ => BannerRole::Main,
    }
}

fn main_button(
    view: &ArrowPageView,
    row: &ActionRow,
    action: &Action,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Button {
    let label = action.label(&view.app.read(cx).translator);
    let act = action.clone();
    controls
        .labelled(id_of(action), role_of(action), action_icon(action), label)
        .disabled(row.is_off(action))
        .on_click(cx.listener(move |view, _, _, cx| view.act(act.clone(), cx)))
}

fn info_button(
    view: &ArrowPageView,
    action: &Action,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> IconButton {
    let label = view.app.read(cx).t(text::PREVIEW);
    controls
        .icon_only(INFO, IconName::Info, label.clone())
        .tooltip(tooltip(label).not_while_open(view.preview.is_open()))
        .look(IconButtonLook::Banner(role_of(action), controls.ink))
        .attached()
        .on_click(cx.listener(|view, _, window, cx| view.toggle_preview(window, cx)))
}

fn main(
    view: &ArrowPageView,
    row: &ActionRow,
    action: &Action,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Div {
    let button = main_button(view, row, action, controls, cx);
    let shown = div().relative().flex().min_w_0();
    let Some(info) = &row.info else {
        return shown.child(button);
    };
    let popover = view
        .preview
        .is_open()
        .then(|| preview(view, action, info, cx));
    shown
        .child(button.joined())
        .child(
            div()
                .flex_none()
                .w(px(INFO_WIDTH))
                .capture_any_mouse_down(cx.listener(|view, _, _, _| view.preview.press()))
                .child(info_button(view, action, controls, cx)),
        )
        .children(popover)
}

fn icon(
    view: &ArrowPageView,
    row: &ActionRow,
    action: &Action,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Option<IconButton> {
    let label = action.label(&view.app.read(cx).translator);
    let act = action.clone();
    let button = controls
        .icon_only(id_of(action), action_icon(action)?, label)
        .disabled(row.is_off(action))
        .on_click(cx.listener(move |view, _, _, cx| view.act(act.clone(), cx)));
    Some(button)
}

fn icons<'a>(
    view: &ArrowPageView,
    row: &ActionRow,
    actions: impl IntoIterator<Item = &'a Action>,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Vec<AnyElement> {
    let actions = actions.into_iter();
    let buttons = actions.filter_map(|action| icon(view, row, action, controls, cx));
    buttons.map(IntoElement::into_any_element).collect()
}

fn progress(
    block: &Progress,
    controls: BannerControls,
) -> ProgressBlock {
    let (verb, line) = (block.verb.clone(), block.line.clone());
    let reported = probe(PROGRESS, Kind::Other, verb.clone(), true, line.clone());
    ProgressBlock::new(verb, line, block.share.unwrap_or_default())
        .keeping_end(block.kept_end.clone())
        .ink(controls.ink)
        .tooltip(PROGRESS, tooltip(block.details.clone()))
        .child(reported)
}

fn lighting_the_slot(
    main: Div,
    view: &ArrowPageView,
) -> impl IntoElement {
    let app = view.app.clone();
    main.id(AROUND_THE_INSTALL).on_hover(move |is_over, _, cx| {
        let pointer = match is_over {
            true => CardPointer::OnInstallButton,
            false => CardPointer::Away,
        };
        app.update(cx, |app, cx| app.point_at_card(pointer, cx));
    })
}

fn first(
    view: &ArrowPageView,
    row: &ActionRow,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Option<AnyElement> {
    if let Some(block) = &row.block {
        return Some(progress(block, controls).into_any_element());
    }
    let main = main(view, row, row.main.as_ref()?, controls, cx);
    Some(match view.app.read(cx).first_launch.is_over() {
        true => main.into_any_element(),
        false => lighting_the_slot(main, view).into_any_element(),
    })
}

pub(super) fn actions(
    view: &ArrowPageView,
    page: &ArrowPage,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Vec<AnyElement> {
    let row = &page.row;
    let beside_the_block = row.main.iter().filter(|_| row.block.is_some());
    let mut shown = Vec::from_iter(first(view, row, controls, cx));
    shown.extend(icons(view, row, beside_the_block, controls, cx));
    if !row.menu.is_empty() {
        shown.push(more_menu(view, controls, cx).into_any_element());
    }
    shown.extend(icons(view, row, &row.icons, controls, cx));
    if let Some(block) = &row.block {
        shown.extend(job_buttons(view, block, controls, cx));
    }
    shown
}
