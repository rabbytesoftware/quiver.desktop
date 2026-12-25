use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Div, SharedString};
use quiver_state::arrow_details::banner::{Action, ProgressBlock as Progress, StepPreview};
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
const JOB_GAP: f32 = 10.0;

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
    action: &Action,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Button {
    let label = action.label(&view.app.read(cx).translator);
    let act = action.clone();
    controls
        .labelled(id_of(action), role_of(action), action_icon(action), label)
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
    action: &Action,
    info: Option<&StepPreview>,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Div {
    let button = main_button(view, action, controls, cx);
    let row = div().relative().flex().flex_none();
    let Some(info) = info else {
        return row.child(button);
    };
    let popover = view
        .preview
        .is_open()
        .then(|| preview(view, action, info, controls.height, cx));
    row.child(button.joined())
        .child(
            div()
                .w(px(INFO_WIDTH))
                .capture_any_mouse_down(cx.listener(|view, _, _, _| view.preview.press()))
                .child(info_button(view, action, controls, cx)),
        )
        .children(popover)
}

fn icon(
    view: &ArrowPageView,
    action: &Action,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Option<IconButton> {
    let label = action.label(&view.app.read(cx).translator);
    let act = action.clone();
    let button = controls
        .icon_only(id_of(action), action_icon(action)?, label)
        .on_click(cx.listener(move |view, _, _, cx| view.act(act.clone(), cx)));
    Some(button)
}

fn progress(
    block: &Progress,
    is_alone: bool,
    controls: BannerControls,
) -> ProgressBlock {
    let (verb, line) = (block.verb.clone(), block.line.clone());
    let reported = probe(PROGRESS, Kind::Other, verb.clone(), true, line.clone());
    let shown = ProgressBlock::new(verb, line, block.share.unwrap_or_default())
        .keeping_end(block.kept_end.clone())
        .ink(controls.ink)
        .height(controls.height)
        .tooltip(PROGRESS, tooltip(block.details.clone()))
        .child(reported);
    match is_alone {
        true => shown.over_the_info_button(),
        false => shown,
    }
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

pub(super) fn actions(
    view: &ArrowPageView,
    page: &ArrowPage,
    controls: BannerControls,
    cx: &mut Context<ArrowPageView>,
) -> Vec<AnyElement> {
    let row = &page.row;
    let mut shown: Vec<AnyElement> = Vec::new();
    if let Some(action) = &row.main {
        let main = main(view, action, row.info.as_ref(), controls, cx);
        shown.push(match view.app.read(cx).first_launch.is_over() {
            true => main.into_any_element(),
            false => lighting_the_slot(main, view).into_any_element(),
        });
    }
    for action in &row.icons {
        let button = icon(view, action, controls, cx);
        shown.extend(button.map(IntoElement::into_any_element));
    }
    if !row.menu.is_empty() {
        shown.push(more_menu(view, controls, cx).into_any_element());
    }
    if let Some(block) = &row.block {
        let shown_progress = progress(block, row.main.is_none(), controls);
        shown.push(match block.buttons.is_empty() {
            true => shown_progress.into_any_element(),
            false => div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(JOB_GAP))
                .child(shown_progress)
                .children(job_buttons(view, block, controls, cx))
                .into_any_element(),
        });
    }
    shown
}
