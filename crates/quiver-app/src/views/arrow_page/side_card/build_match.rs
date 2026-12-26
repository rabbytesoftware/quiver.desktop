use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, SharedString};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::domain::InferenceConfidence;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::{Key, Translator};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{tooltip, Icon, IconName, Level, LevelMeter, Palette, TipExt};

use super::section;

const BUILD_MATCH: &str = "arrow.build-match";
const WARNING_TEXT: f32 = 12.5;
const WARNING_LINE: f32 = 1.4 * WARNING_TEXT;
const WARNING_ABOVE: f32 = 6.0;
const WARNING_HEIGHT: f32 = 22.0;
const WARNING_GAP: f32 = 8.0;
const WARNING_ICON: f32 = 14.0;

fn level_of(confidence: InferenceConfidence) -> (Level, Key) {
    match confidence {
        InferenceConfidence::Low => (Level::Low, text::LOW),
        InferenceConfidence::Medium => (Level::Medium, text::MEDIUM),
        InferenceConfidence::High => (Level::High, text::HIGH),
    }
}

fn warning(
    words: String,
    palette: &Palette,
) -> Div {
    let icon = Icon::new(IconName::WarningCircle)
        .size(WARNING_ICON)
        .color(palette.level_warning);
    div()
        .flex()
        .items_center()
        .min_h(px(WARNING_HEIGHT))
        .gap(px(WARNING_GAP))
        .mt(px(WARNING_ABOVE))
        .text_size(px(WARNING_TEXT))
        .line_height(px(WARNING_LINE))
        .font_weight(FontWeight::MEDIUM)
        .child(div().flex_none().child(icon))
        .child(div().min_w_0().child(words))
}

pub(super) fn build_match(
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &App,
) -> Option<Div> {
    let found = side.build_match.as_ref()?;
    let level = found.level.map(level_of);
    let word = level.map(|(_, word)| tr.t(word)).unwrap_or_default();
    let meter = level.map(|(level, word)| LevelMeter::new(level, tr.t(word)));
    let warnings: Vec<String> = found.warnings.iter().map(|key| tr.t(*key)).collect();
    let spoken = SharedString::from(warnings.join("; "));
    let warnings = warnings.into_iter().map(|words| warning(words, palette));
    let shown = div()
        .id(BUILD_MATCH)
        .relative()
        .child(section(text::BUILD_MATCH, tr, cx))
        .children(meter)
        .children(warnings)
        .child(probe(BUILD_MATCH, Kind::Text, word, true, spoken))
        .tip(tooltip(tr.t(text::AUTO_MADE_BY)));
    Some(div().child(shown))
}
