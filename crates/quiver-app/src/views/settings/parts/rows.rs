use gpui::prelude::*;
use gpui::{div, px, AnyElement, Div, FontWeight, IntoElement, SharedString};
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Palette, TrackedText};

const SECTION_GAP: f32 = 32.0;
const HEADING_GAP: f32 = 4.0;
const ROW_HEIGHT: f32 = 52.0;
const ROW_PADDING: f32 = 6.0;
const COLUMN_GAP: f32 = 16.0;
const CONTROL_GAP: f32 = 8.0;
const DESCRIPTION_GAP: f32 = 2.0;

pub fn section(
    p: &Palette,
    title: impl Into<SharedString>,
    rows: Vec<AnyElement>,
) -> impl IntoElement {
    let heading = TrackedText::new(title, 22.0, 24.2, -0.66, p.foreground)
        .family(FontFamily::Display.family())
        .weight(FontWeight::SEMIBOLD);
    div()
        .mb(px(SECTION_GAP))
        .flex()
        .flex_col()
        .child(div().pb(px(HEADING_GAP)).child(heading))
        .children(rows)
}

/// One setting. `controls` sit at the right edge; `id` names the row for the e2e bridge.
pub fn row(
    p: &Palette,
    id: &str,
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    controls: Vec<AnyElement>,
) -> AnyElement {
    row_with_reset(p, id, label, description, controls, None)
}

pub fn row_with_reset(
    p: &Palette,
    id: &str,
    label: impl Into<SharedString>,
    description: Option<SharedString>,
    controls: Vec<AnyElement>,
    reset: Option<AnyElement>,
) -> AnyElement {
    let label: SharedString = label.into();
    let described = description
        .clone()
        .map(|text| probe(format!("{id}.description"), Kind::Text, text, true, ""));
    let text = div()
        .flex_1()
        .min_w_0()
        .child(labelled(p, label.clone(), reset))
        .children(description.map(|text| explained(p, text)));
    let controls = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(CONTROL_GAP))
        .children(controls);
    div()
        .relative()
        .flex()
        .items_center()
        .gap(px(COLUMN_GAP))
        .min_h(px(ROW_HEIGHT))
        .py(px(ROW_PADDING))
        .child(text)
        .child(controls)
        .children(described)
        .child(probe(format!("{id}.row"), Kind::Other, label, true, ""))
        .into_any_element()
}

fn labelled(
    p: &Palette,
    label: SharedString,
    reset: Option<AnyElement>,
) -> Div {
    let label = div()
        .text_size(px(13.0))
        .line_height(px(18.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.foreground)
        .child(label);
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(label)
        .children(reset)
}

fn explained(
    p: &Palette,
    text: SharedString,
) -> Div {
    div()
        .mt(px(DESCRIPTION_GAP))
        .text_size(px(12.0))
        .line_height(px(17.4))
        .text_color(p.muted_foreground)
        .child(text)
}

/// Wraps a control so the e2e bridge can find and drive it (the kit's switches and selects report
/// nothing themselves).
pub fn probed(
    control: impl IntoElement,
    id: String,
    kind: Kind,
    label: SharedString,
    state: String,
) -> AnyElement {
    div()
        .relative()
        .child(control)
        .child(probe(id, kind, label, true, state))
        .into_any_element()
}

/// A small outline button that reports itself as `probe_id`.
pub fn small_button(
    probe_id: &str,
    label: impl Into<SharedString>,
    tone: quiver_ui::ButtonTone,
    enabled: bool,
    on_click: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    quiver_ui::Button::new(SharedString::from(probe_id.replace('.', "-")))
        .tone(tone)
        .size(quiver_ui::ButtonSize::Small)
        .disabled(!enabled)
        .label(label.clone())
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(probe(probe_id.to_owned(), Kind::Button, label, enabled, ""))
        .into_any_element()
}

/// The reset affordance beside a row's label: a 20px icon button, kept in the layout but invisible
/// while the row is at its default (as in the old app).
pub fn reset_button(
    p: &Palette,
    probe_id: &str,
    label: impl Into<SharedString>,
    can_reset: bool,
    on_click: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let color = p.muted_foreground;
    let hover = p.soft;
    let slot = div()
        .relative()
        .flex_none()
        .size(px(20.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center();
    if !can_reset {
        return slot.into_any_element();
    }
    slot.id(SharedString::from(probe_id.replace('.', "-")))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(
            quiver_ui::Icon::new(quiver_ui::IconName::ArrowCounterClockwise)
                .size(12.)
                .color(color),
        )
        .child(probe(probe_id.to_owned(), Kind::Button, label, true, ""))
        .into_any_element()
}
