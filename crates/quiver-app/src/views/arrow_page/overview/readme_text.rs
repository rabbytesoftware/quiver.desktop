use gpui::prelude::*;
use gpui::{
    px, relative, rems, App, Div, FontWeight, Pixels, SharedString, StyleRefinement, Window,
};
use gpui_component::text::{TextView, TextViewStyle};
use quiver_theme::{FontFamily, Mode};
use quiver_ui::ActiveQuiver;

pub(super) const TEXT: f32 = 14.0;
pub(super) const LINE: f32 = 22.0;
const FIRST_HEADING: f32 = 18.0;
const SECOND_HEADING: f32 = 16.0;
const HEADING_LINE: f32 = 1.25;
const PADDED_UNDER_A_HEADING: f32 = 0.3;
const TABLE: f32 = 12.5;
const PADDED_UNDER_A_TABLE: f32 = 1.0;
const CODE: f32 = 12.0;
const CODE_LINE: f32 = 1.6;
const CODE_PADDING_X: f32 = 12.0;
const CODE_PADDING_Y: f32 = 10.0;

pub(super) struct ReadmeText<'a> {
    pub window: &'a mut Window,
    pub cx: &'a mut App,
}

fn heading_size(level: usize) -> Pixels {
    px(match level {
        1 => FIRST_HEADING,
        2 => SECOND_HEADING,
        _ => TEXT,
    })
}

fn code_block() -> StyleRefinement {
    let mut look = StyleRefinement::default()
        .px(px(CODE_PADDING_X))
        .py(px(CODE_PADDING_Y))
        .rounded_none()
        .font_family(FontFamily::Mono.family())
        .text_size(px(CODE))
        .line_height(relative(CODE_LINE))
        .whitespace_nowrap();
    look.overflow.x = Some(gpui::Overflow::Scroll);
    look.restrict_scroll_to_axis = Some(true);
    look
}

fn style() -> TextViewStyle {
    TextViewStyle::default()
        .paragraph_gap(rems(0.0))
        .code_block(code_block())
}

fn first_level(heading: &str) -> String {
    format!("#{}", heading.trim_start_matches('#'))
}

impl ReadmeText<'_> {
    fn drawn(
        &mut self,
        place: String,
        source: String,
        style: TextViewStyle,
    ) -> TextView {
        let mode = match self.cx.quiver().mode {
            Mode::Light => "light",
            Mode::Dark => "dark",
        };
        let id = SharedString::from(format!("{place}.{mode}"));
        TextView::markdown(id, source, self.window, self.cx)
            .style(style)
            .selectable(true)
            .text_size(px(TEXT))
            .line_height(px(LINE))
    }

    pub fn words(
        &mut self,
        place: String,
        source: &str,
    ) -> TextView {
        self.drawn(place, source.to_owned(), style())
    }

    pub fn whole(
        &mut self,
        place: String,
        source: &str,
    ) -> TextView {
        let sizes = style().heading_font_size(|level, _| heading_size(usize::from(level)));
        self.drawn(place, source.to_owned(), sizes)
    }

    pub fn heading(
        &mut self,
        place: String,
        level: usize,
        source: &str,
    ) -> Div {
        let size = heading_size(level);
        let style = TextViewStyle {
            heading_base_font_size: size,
            ..style()
        };
        let style = style.heading_font_size(|_, base| base);
        let ink = self.cx.quiver().palette.foreground;
        let words = self
            .drawn(place, first_level(source), style)
            .font_family(FontFamily::Display.family())
            .font_weight(FontWeight::BOLD)
            .line_height(size * HEADING_LINE)
            .text_color(ink);
        without_the_padding(words, PADDED_UNDER_A_HEADING)
    }

    pub fn table(
        &mut self,
        place: String,
        source: &str,
    ) -> Div {
        let words = self.words(place, source).text_size(px(TABLE));
        without_the_padding(words, PADDED_UNDER_A_TABLE)
    }
}

fn without_the_padding(
    words: TextView,
    padded: f32,
) -> Div {
    gpui::div().mb(rems(-padded)).child(words)
}
