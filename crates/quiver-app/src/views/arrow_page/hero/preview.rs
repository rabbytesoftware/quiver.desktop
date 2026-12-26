use gpui::prelude::*;
use gpui::{div, px, Context, Div, FontWeight, Window};
use quiver_state::arrow_details::banner::{Action, StepPreview};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::arrow_details::steps::StepLine;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Params;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Palette, Popover, TrackedText, WordButton};

use crate::views::arrow_page::ArrowPageView;

pub(super) const INFO: &str = "arrow.preview";
const POPOVER: &str = "arrow.preview.steps";
const CONFIGURE: &str = "arrow.preview.configure";
const WIDTH: f32 = 380.0;
const BELOW_THE_BUTTON: f32 = 6.0;
const TITLE: f32 = 14.0;
const TITLE_LINE: f32 = 1.3 * TITLE;
const SMALL: f32 = 12.0;
const SMALL_LINE: f32 = 1.4 * SMALL;
const UNDER_THE_TITLE: f32 = -10.0;
const STEP_GAP: f32 = 10.0;
const TITLE_TRACKING: f32 = -0.02 * TITLE;
const NUMBER_WIDTH: f32 = 18.0;
const NUMBER_GAP: f32 = 10.0;
const USES_GAP: f32 = 12.0;

fn step(
    number: usize,
    step: &StepLine,
    palette: &Palette,
) -> Div {
    let quiet = palette.muted_foreground;
    let number = div()
        .flex_none()
        .w(px(NUMBER_WIDTH))
        .text_size(px(SMALL))
        .line_height(px(SMALL_LINE))
        .text_color(quiet)
        .child(number.to_string());
    let line = (!step.line.is_empty()).then(|| {
        div()
            .text_size(px(SMALL))
            .line_height(px(SMALL_LINE))
            .text_color(quiet)
            .child(step.line.clone())
    });
    let words = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_size(px(SMALL))
                .line_height(px(SMALL_LINE))
                .font_weight(FontWeight::MEDIUM)
                .text_color(quiet)
                .child(step.title.clone()),
        )
        .children(line);
    div().flex().gap(px(NUMBER_GAP)).child(number).child(words)
}

fn uses(
    view: &ArrowPageView,
    variables: &[String],
    palette: &Palette,
    cx: &mut Context<ArrowPageView>,
) -> Option<Div> {
    if variables.is_empty() {
        return None;
    }
    let tr = view.app.read(cx).translator;
    let named = Params::new().with("variables", variables.join(", "));
    let configure = WordButton::new(
        CONFIGURE,
        tr.t(text::CONFIGURE),
        cx.listener(|view, _, _, cx| {
            view.close_preview(cx);
            view.open_settings(SettingsSection::Variables, cx);
        }),
    );
    let row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(USES_GAP))
        .text_size(px(SMALL))
        .text_color(palette.muted_foreground)
        .child(div().min_w_0().child(tr.t_with(text::USES, &named)))
        .child(configure);
    Some(row)
}

pub(super) fn preview(
    view: &ArrowPageView,
    action: &Action,
    info: &StepPreview,
    button_height: f32,
    cx: &mut Context<ArrowPageView>,
) -> Div {
    let palette = cx.quiver().palette;
    let tr = view.app.read(cx).translator;
    let title = action.label(&tr);
    let page = cx.entity();
    let dismiss = move |_: &mut Window, cx: &mut gpui::App| {
        page.update(cx, |view, cx| view.close_preview(cx));
    };
    let steps = info.steps.iter().enumerate();
    let steps = steps.map(|(index, line)| step(index + 1, line, &palette));
    let card = Popover::new(POPOVER, WIDTH, &view.preview.focus, dismiss)
        .child(
            TrackedText::new(
                title.clone(),
                TITLE,
                TITLE_LINE,
                TITLE_TRACKING,
                palette.foreground,
            )
            .weight(FontWeight::SEMIBOLD)
            .family(FontFamily::Sans.family()),
        )
        .child(
            div()
                .mt(px(UNDER_THE_TITLE))
                .text_size(px(SMALL))
                .line_height(px(SMALL_LINE))
                .text_color(palette.muted_foreground)
                .child(tr.t(text::PREVIEW)),
        )
        .child(div().flex().flex_col().gap(px(STEP_GAP)).children(steps))
        .children(uses(view, &info.variables, &palette, cx))
        .child(probe(POPOVER, Kind::Dialog, title, true, ""));
    div()
        .absolute()
        .left_0()
        .top(px(button_height + BELOW_THE_BUTTON))
        .child(card)
}

impl ArrowPageView {
    pub(super) fn toggle_preview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.preview.toggle();
        if self.preview.is_open() {
            window.focus(&self.preview.focus);
        }
        cx.notify();
    }

    pub(super) fn close_preview(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.preview.close();
        cx.notify();
    }
}
