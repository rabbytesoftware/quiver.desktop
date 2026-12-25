use gpui::prelude::*;
use gpui::{div, px, Div, FontWeight};
use quiver_state::arrow_details::inspect::{Inspected, MethodGroup, RowIcon, StepRow};
use quiver_state::i18n::en::arrow_page::inspect as keys;
use quiver_state::i18n::Translator;
use quiver_theme::FontFamily;
use quiver_ui::{words, Icon, IconName, Palette, Tag, TrackedText};

const TITLE: f32 = 21.0;
const TITLE_TRACKING: f32 = -0.03 * TITLE;
const TITLE_BELOW: f32 = 12.0;
const GROUP_GAP: f32 = 26.0;
const TITLE_GAP: f32 = 10.0;
const NOTE: f32 = 12.0;
const AVAILABLE: f32 = 13.0;
const AVAILABLE_ABOVE: f32 = -4.0;
const ROWS_GAP: f32 = 2.0;
const ROW_PADDING: f32 = 8.0;
const ROW_GAP: f32 = 10.0;
const ICON_COLUMN: f32 = 22.0;
const ICON: f32 = 18.0;
const ICON_ABOVE: f32 = 1.0;
const TEXT: f32 = 14.0;
const TEXT_GAP: f32 = 8.0;
const LINE_ABOVE: f32 = 2.0;
const LINE: f32 = 12.0;
const LINE_HEIGHT: f32 = 1.45 * LINE;
const FOOT_ABOVE: f32 = 30.0;
const FOOT_PADDING: f32 = 14.0;
const FOOT_GAP_X: f32 = 18.0;
const FOOT_GAP_Y: f32 = 4.0;

fn icon(icon: RowIcon) -> IconName {
    match icon {
        RowIcon::Download => IconName::ArrowLineDown,
        RowIcon::Folder => IconName::FolderOpen,
        RowIcon::Command => IconName::TerminalWindow,
        RowIcon::Stop => IconName::Stop,
        RowIcon::App => IconName::Desktop,
        RowIcon::Terminal => IconName::Terminal,
        RowIcon::Port => IconName::ShareNetwork,
        RowIcon::Remove => IconName::Trash,
        RowIcon::Other => IconName::Info,
    }
}

fn step(
    row: &StepRow,
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let picture = div()
        .flex_none()
        .w(px(ICON_COLUMN))
        .pt(px(ICON_ABOVE))
        .child(
            Icon::new(icon(row.icon))
                .size(ICON)
                .color(palette.muted_foreground),
        );
    let admin = row.needs_admin.then(|| Tag::new(tr.t(keys::NEEDS_ADMIN)));
    let title = div()
        .flex()
        .items_center()
        .gap(px(TEXT_GAP))
        .text_size(px(TEXT))
        .font_weight(FontWeight::MEDIUM)
        .child(div().min_w_0().child(words(row.title.clone())))
        .children(admin);
    let line = row.line.clone().map(|line| {
        div()
            .mt(px(LINE_ABOVE))
            .font_family(FontFamily::Mono.family())
            .text_size(px(LINE))
            .line_height(px(LINE_HEIGHT))
            .text_color(palette.muted_foreground)
            .child(words(line))
    });
    let selector = format!("{}.step", row.title);
    div()
        .debug_selector(move || selector)
        .flex()
        .gap(px(ROW_GAP))
        .py(px(ROW_PADDING))
        .child(picture)
        .child(div().flex_1().min_w_0().child(title).children(line))
}

fn group(
    group: &MethodGroup,
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let selector = format!("{}.group", group.title);
    let title = TrackedText::new(
        group.title.clone(),
        TITLE,
        TITLE,
        TITLE_TRACKING,
        palette.foreground,
    )
    .family(FontFamily::Display.family())
    .weight(FontWeight::SEMIBOLD);
    let extra = group.is_custom.then(|| {
        div()
            .font_family(FontFamily::Mono.family())
            .text_size(px(NOTE))
            .text_color(palette.muted_foreground)
            .child(words(tr.t(keys::EXTRA)))
    });
    let available = group.available.clone().map(|available| {
        div()
            .mt(px(AVAILABLE_ABOVE))
            .mb(px(TITLE_BELOW))
            .text_size(px(AVAILABLE))
            .text_color(palette.muted_foreground)
            .child(words(available))
    });
    let rows = group.rows.iter().map(|row| step(row, tr, palette));
    div()
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(TITLE_GAP))
                .mb(px(TITLE_BELOW))
                .child(div().debug_selector(move || selector).child(title))
                .children(extra),
        )
        .children(available)
        .child(div().flex().flex_col().gap(px(ROWS_GAP)).children(rows))
}

pub(super) fn what_it_does(
    inspected: &Inspected,
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let groups = inspected.groups.iter();
    let foot = div()
        .flex()
        .flex_wrap()
        .gap_x(px(FOOT_GAP_X))
        .gap_y(px(FOOT_GAP_Y))
        .mt(px(FOOT_ABOVE))
        .pt(px(FOOT_PADDING))
        .border_t_1()
        .border_color(palette.line)
        .text_size(px(NOTE))
        .text_color(palette.muted_foreground)
        .children(inspected.foot.iter().cloned().map(words));
    div()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(GROUP_GAP))
                .children(groups.map(|part| group(part, tr, palette))),
        )
        .child(foot)
}
