use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Div, Window};
use quiver_state::arrow_details::readme::{BlockKind, ReadmeBlock};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, READING_OPACITY};

use super::readme_list::list;
use super::readme_text::ReadmeText;

const README: &str = "arrow.readme";
pub(in crate::views::arrow_page) const ABOVE_A_BLOCK: f32 = 10.0;
const ABOVE_A_HEADING: f32 = 24.0;

#[derive(Default)]
pub(in crate::views::arrow_page) struct Readme {
    source: String,
    blocks: Vec<ReadmeBlock>,
}

fn above(
    index: usize,
    kind: &BlockKind,
) -> f32 {
    match (index, kind) {
        (0, _) => 0.0,
        (_, BlockKind::Heading(_)) => ABOVE_A_HEADING,
        _ => ABOVE_A_BLOCK,
    }
}

fn drawn(
    index: usize,
    block: &ReadmeBlock,
    text: &mut ReadmeText<'_>,
) -> AnyElement {
    let place = format!("{README}.{index}");
    match &block.kind {
        BlockKind::Text => text.words(place, &block.text).into_any_element(),
        BlockKind::WithCode(pieces) => text.with_code(place, pieces).into_any_element(),
        BlockKind::Table => text.table(place, &block.text).into_any_element(),
        BlockKind::Heading(level) => text.heading(place, *level, &block.text).into_any_element(),
        BlockKind::List(items) => list(&place, items, text).into_any_element(),
    }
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
        let ink = cx.quiver().palette.foreground.opacity(READING_OPACITY);
        let mut text = ReadmeText { window, cx };
        let blocks: Vec<Div> = self
            .blocks
            .iter()
            .enumerate()
            .map(|(index, block)| {
                let selector = format!("{README}.{index}");
                div()
                    .debug_selector(move || selector)
                    .w_full()
                    .mt(px(above(index, &block.kind)))
                    .child(drawn(index, block, &mut text))
            })
            .collect();
        let column = div()
            .debug_selector(|| README.into())
            .relative()
            .flex()
            .flex_col()
            .text_color(ink)
            .children(blocks)
            .child(probe(README, Kind::Text, "README", true, ""));
        Some(column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blocks_follow_the_text() {
        let mut readme = Readme::default();
        for (source, kinds) in [
            (
                Some("# One\n\ntext"),
                vec![BlockKind::Heading(1), BlockKind::Text],
            ),
            (Some("### Three"), vec![BlockKind::Heading(3)]),
            (None, vec![]),
        ] {
            readme.follow(source);
            let shown: Vec<_> = readme
                .blocks
                .iter()
                .map(|block| block.kind.clone())
                .collect();
            assert_eq!(shown, kinds);
        }
    }

    #[test]
    fn every_heading_has_more_room_above_it_than_text() {
        let kinds = [1, 2, 3, 4].map(BlockKind::Heading);
        assert_eq!(kinds.each_ref().map(|kind| above(1, kind)), [24.0; 4]);
        assert_eq!(above(1, &BlockKind::Text), 10.0);
        assert_eq!(above(0, &kinds[0]), 0.0);
    }
}
