use gpui::prelude::*;
use gpui::{div, px, rems, App, Div, SharedString, Window};
use gpui_component::text::{TextView, TextViewStyle};
use quiver_state::arrow_details::readme::ReadmeBlock;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::ActiveQuiver;

const README: &str = "arrow.readme";
const TEXT: f32 = 14.0;
const LINE: f32 = 22.0;
const INK: f32 = 0.78;
const FIRST_HEADING: f32 = 18.0;
const SECOND_HEADING: f32 = 16.0;
const ABOVE_TEXT: f32 = 10.0;
const ABOVE_A_LARGE_HEADING: f32 = 24.0;
const ABOVE_A_THIRD_HEADING: f32 = 20.0;
const ABOVE_A_SMALL_HEADING: f32 = 16.0;

#[derive(Default)]
pub(in crate::views::arrow_page) struct Readme {
    source: String,
    blocks: Vec<ReadmeBlock>,
}

fn above(block: &ReadmeBlock) -> f32 {
    match block.heading {
        0 => ABOVE_TEXT,
        1 | 2 => ABOVE_A_LARGE_HEADING,
        3 => ABOVE_A_THIRD_HEADING,
        _ => ABOVE_A_SMALL_HEADING,
    }
}

fn style() -> TextViewStyle {
    TextViewStyle::default()
        .paragraph_gap(rems(0.0))
        .heading_font_size(|level, _| match level {
            1 => px(FIRST_HEADING),
            2 => px(SECOND_HEADING),
            _ => px(TEXT),
        })
}

impl Readme {
    pub fn follow(
        &mut self,
        source: Option<&str>,
    ) {
        let source = source.unwrap_or_default();
        if self.source == source {
            return;
        }
        self.source = source.to_owned();
        self.blocks = ReadmeBlock::all_of(source);
    }

    pub fn drawn(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Div> {
        if self.blocks.is_empty() {
            return None;
        }
        let ink = cx.quiver().palette.foreground.opacity(INK);
        let mut column = div().relative().flex().flex_col();
        for (index, block) in self.blocks.iter().enumerate() {
            let id = SharedString::from(format!("{README}.{index}"));
            let gap = match index {
                0 => 0.0,
                _ => above(block),
            };
            let text = TextView::markdown(id, block.text.clone(), window, cx)
                .style(style())
                .selectable(true)
                .text_size(px(TEXT))
                .line_height(px(LINE))
                .text_color(ink);
            column = column.child(div().mt(px(gap)).child(text));
        }
        Some(column.child(probe(README, Kind::Text, "README", true, "")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blocks_follow_the_text() {
        let mut readme = Readme::default();
        for (source, headings) in [
            (Some("# One\n\ntext"), vec![1, 0]),
            (Some("### Three"), vec![3]),
            (None, vec![]),
        ] {
            readme.follow(source);
            let shown: Vec<usize> = readme.blocks.iter().map(|block| block.heading).collect();
            assert_eq!(shown, headings);
        }
    }

    #[test]
    fn a_heading_has_more_room_above_it_than_text() {
        let gaps = [0, 1, 2, 3, 4].map(|heading| {
            above(&ReadmeBlock {
                text: String::new(),
                heading,
            })
        });
        assert_eq!(gaps, [10.0, 24.0, 24.0, 20.0, 16.0]);
    }
}
