use gpui::prelude::*;
use gpui::{div, px, relative, AnyElement, Div, FontWeight, SharedString};
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{words, ArrowIcon, CutText, HostedText, Palette, TrackedText};

const HEADING: f32 = 20.0;
const HEADING_LINE: f32 = 1.1 * HEADING;
const HEADING_TRACKING: f32 = -0.03 * HEADING;
const HEADING_BELOW: f32 = 6.0;
const FIRST_HEADING_ABOVE: f32 = 10.0;
const HEADING_ABOVE: f32 = 22.0;
const ROW_HEIGHT: f32 = 48.0;
const DESCRIBED_PADDING: f32 = 8.0;
const COLUMN_GAP: f32 = 16.0;
const CONTROL_GAP: f32 = 8.0;
const TEXTS_AT_LEAST: f32 = 1.0 / 3.0;
const LABEL: f32 = 14.0;
const LABEL_LINE: f32 = 18.0;
const MONO_LABEL: f32 = 13.0;
const DESCRIPTION: f32 = 13.0;
const DESCRIPTION_LINE: f32 = 1.45 * DESCRIPTION;
const DESCRIPTION_ABOVE: f32 = 2.0;
const ADDRESS: f32 = 11.5;
const ADDRESS_LINE: f32 = 1.45 * ADDRESS;
const VALUE: f32 = 13.0;
const VALUE_LINE: f32 = 1.4 * VALUE;
const ICON_GAP: f32 = 12.0;
const FAILED: f32 = 11.5;
const FAILED_LINE: f32 = 1.3 * FAILED;
const FAILED_BELOW: f32 = 8.0;
const FAILED_ABOVE: f32 = -4.0;

pub struct SettingRow {
    label: SharedString,
    family: FontFamily,
    description: Option<SharedString>,
    controls: Vec<AnyElement>,
}

impl SettingRow {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            family: FontFamily::Sans,
            description: None,
            controls: Vec::new(),
        }
    }

    pub fn family(
        mut self,
        family: FontFamily,
    ) -> Self {
        self.family = family;
        self
    }

    pub fn description(
        mut self,
        text: impl Into<SharedString>,
    ) -> Self {
        self.description = Some(text.into()).filter(|text: &SharedString| !text.is_empty());
        self
    }

    pub fn control(
        mut self,
        control: impl IntoElement,
    ) -> Self {
        self.controls.push(control.into_any_element());
        self
    }

    pub fn drawn(
        self,
        palette: &Palette,
    ) -> Div {
        let size = match self.family {
            FontFamily::Mono => MONO_LABEL,
            _ => LABEL,
        };
        let is_described = self.description.is_some();
        let selector = format!("{}.row", self.label);
        let controls = format!("{}.controls", self.label);
        let controls = beside(self.controls)
            .debug_selector(move || controls)
            .min_w_0()
            .text_right();
        let label = div().font_family(self.family.family()).child(
            TrackedText::inherit_color(self.label, size, LABEL_LINE, 0.0)
                .weight(FontWeight::SEMIBOLD)
                .wrap(),
        );
        let description = self.description.map(|text| described(text, palette));
        let texts = div()
            .flex_1()
            .min_w(relative(TEXTS_AT_LEAST))
            .child(label)
            .children(description);
        framed(texts, controls)
            .debug_selector(move || selector)
            .when(is_described, |row| row.py(px(DESCRIBED_PADDING)))
    }
}

fn described(
    text: SharedString,
    palette: &Palette,
) -> Div {
    div()
        .mt(px(DESCRIPTION_ABOVE))
        .text_size(px(DESCRIPTION))
        .line_height(px(DESCRIPTION_LINE))
        .text_color(palette.muted_foreground)
        .child(words(text))
}

fn beside(controls: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(CONTROL_GAP))
        .children(controls)
}

fn framed(
    texts: Div,
    controls: Div,
) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .gap(px(COLUMN_GAP))
        .min_h(px(ROW_HEIGHT))
        .child(texts)
        .child(controls)
}

pub fn arrow_row(
    icon: ArrowIcon,
    name: SharedString,
    address: HostedText,
    controls: Vec<AnyElement>,
    palette: &Palette,
) -> Div {
    let name = div()
        .text_size(px(LABEL))
        .line_height(px(LABEL_LINE))
        .font_weight(FontWeight::SEMIBOLD)
        .child(CutText::new(name));
    let address = div()
        .mt(px(DESCRIPTION_ABOVE))
        .font_family(FontFamily::Mono.family())
        .text_size(px(ADDRESS))
        .line_height(px(ADDRESS_LINE))
        .text_color(palette.muted_foreground)
        .child(address.on_one_line());
    let texts = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(ICON_GAP))
        .child(icon)
        .child(div().flex_1().min_w_0().child(name).child(address));
    framed(texts, beside(controls).flex_none()).py(px(DESCRIBED_PADDING))
}

pub fn mono_value(
    text: impl Into<SharedString>,
    palette: &Palette,
) -> Div {
    let text = TrackedText::new(text, VALUE, VALUE_LINE, 0.0, palette.muted_foreground);
    let text = text.family(FontFamily::Mono.family()).wrap();
    div().min_w_0().child(text)
}

pub fn value(
    text: impl Into<SharedString>,
    palette: &Palette,
) -> Div {
    div()
        .min_w_0()
        .text_size(px(VALUE))
        .text_color(palette.muted_foreground)
        .child(words(text))
}

pub fn failed_line(
    id: String,
    message: String,
    palette: &Palette,
) -> Div {
    let selector = id.clone();
    div()
        .debug_selector(move || selector)
        .relative()
        .mt(px(FAILED_ABOVE))
        .pb(px(FAILED_BELOW))
        .text_size(px(FAILED))
        .line_height(px(FAILED_LINE))
        .text_right()
        .text_color(palette.destructive)
        .child(words(message.clone()))
        .child(probe(id, Kind::Text, message, true, ""))
}

fn heading(
    title: SharedString,
    palette: &Palette,
) -> Div {
    let selector = format!("{title}.heading");
    let title = TrackedText::new(
        title,
        HEADING,
        HEADING_LINE,
        HEADING_TRACKING,
        palette.foreground,
    )
    .family(FontFamily::Display.family())
    .weight(FontWeight::SEMIBOLD);
    div()
        .debug_selector(move || selector)
        .mb(px(HEADING_BELOW))
        .child(title)
}

pub fn first_heading(
    title: impl Into<SharedString>,
    palette: &Palette,
) -> Div {
    heading(title.into(), palette).mt(px(FIRST_HEADING_ABOVE))
}

pub fn next_heading(
    title: impl Into<SharedString>,
    palette: &Palette,
) -> Div {
    heading(title.into(), palette).mt(px(HEADING_ABOVE))
}
