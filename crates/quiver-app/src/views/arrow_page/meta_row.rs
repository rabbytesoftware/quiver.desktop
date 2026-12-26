use gpui::prelude::*;
use gpui::{div, px, Context, Div, FontWeight};
use quiver_state::arrow_details::page::{MetaRow, ParentLink};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::{Params, Translator};
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, Button, ButtonSize, Chip, Icon, IconName, Tag, TipExt};

use super::{inspect_dialog, ArrowPageView};

const ABOVE: f32 = 14.0;
const GAP: f32 = 10.0;
const ICON: f32 = 14.0;
const COUNT: f32 = 10.0;
const COUNT_OPACITY: f32 = 0.6;
const COUNT_BEFORE: f32 = 8.0;
const AUTO_MADE: &str = "arrow.auto-made";
const PARENT: &str = "arrow.parent";
const SETTINGS: &str = "arrow.open-settings";
const INSPECT: &str = "arrow.open-inspect";

fn auto_made(tr: &Translator) -> impl IntoElement {
    let (label, tip) = (tr.t(text::AUTO_MADE), tr.t(text::AUTO_MADE_BY));
    let reported = probe(AUTO_MADE, Kind::Text, label.clone(), true, tip.clone());
    div()
        .id(AUTO_MADE)
        .child(Tag::new(label).child(reported))
        .tip(tooltip(tip))
}

fn parent_chip(
    parent: &ParentLink,
    tr: &Translator,
    cx: &mut Context<ArrowPageView>,
) -> Chip {
    let named = Params::new().with("app", parent.name.as_str());
    let namespace = parent.namespace.clone();
    Chip::new(PARENT, tr.t_with(text::EXTENSION_FOR, &named))
        .icon(IconName::PuzzlePiece)
        .on_click(cx.listener(move |view, _, _, cx| {
            view.app
                .update(cx, |app, cx| app.open_arrow(&namespace, None, cx));
        }))
}

fn button(
    id: &'static str,
    label: String,
    icon: IconName,
) -> Button {
    Button::new(id)
        .size(ButtonSize::Small)
        .child(Icon::new(icon).size(ICON))
        .label(label.clone())
        .child(probe(id, Kind::Button, label, true, ""))
}

fn settings(
    row: &MetaRow,
    tr: &Translator,
    cx: &mut Context<ArrowPageView>,
) -> Option<Button> {
    let count = (row.variables > 0).then(|| {
        div()
            .font_family(FontFamily::Mono.family())
            .font_weight(FontWeight::MEDIUM)
            .ml(px(COUNT_BEFORE))
            .text_size(px(COUNT))
            .opacity(COUNT_OPACITY)
            .child(row.variables.to_string())
    });
    row.has_settings.then(|| {
        button(SETTINGS, tr.t(text::SETTINGS), IconName::Gear)
            .children(count)
            .on_click(cx.listener(|view, _, _, cx| {
                view.open_settings(SettingsSection::General, cx);
            }))
    })
}

fn inspect(
    row: &MetaRow,
    tr: &Translator,
    cx: &mut Context<ArrowPageView>,
) -> Option<Button> {
    row.can_inspect.then(|| {
        button(INSPECT, tr.t(text::INSPECT), IconName::MagnifyingGlass)
            .on_click(cx.listener(|view, _, _, cx| inspect_dialog::open(&view.arrow, cx)))
    })
}

pub(super) fn meta_row(
    view: &ArrowPageView,
    row: &MetaRow,
    cx: &mut Context<ArrowPageView>,
) -> Div {
    let tr = view.app.read(cx).translator;
    let parent = row
        .parent
        .as_ref()
        .map(|parent| parent_chip(parent, &tr, cx));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(GAP))
        .pt(px(ABOVE))
        .children(row.is_auto_made.then(|| auto_made(&tr)))
        .children(row.tags.iter().cloned().map(Tag::new))
        .children(parent)
        .child(div().flex_1())
        .children(settings(row, &tr, cx))
        .children(inspect(row, &tr, cx))
}
