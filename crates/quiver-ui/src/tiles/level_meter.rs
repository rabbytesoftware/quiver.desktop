use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, Hsla, SharedString, Window};
use quiver_theme::FontFamily;

use crate::style::active_quiver::ActiveQuiver;
use crate::style::palette::Palette;
use crate::text::tracked_text::TrackedText;
use crate::tiles::level::Level;

const BAR_HEIGHT: f32 = 8.0;
const BAR_GAP: f32 = 3.0;
const SMALL_BAR: f32 = 6.0;
const SMALL_GAP: f32 = 2.0;
const EMPTY_OPACITY: f32 = 0.12;
const WORD_GAP: f32 = 12.0;
const WORD_TEXT: f32 = 15.0;
const WORD_LINE: f32 = 18.0;
const WORD_TRACKING: f32 = -0.02 * WORD_TEXT;

#[derive(IntoElement)]
pub struct LevelMeter {
    level: Level,
    word: Option<SharedString>,
}

impl LevelMeter {
    pub fn new(
        level: Level,
        word: impl Into<SharedString>,
    ) -> Self {
        Self {
            level,
            word: Some(word.into()),
        }
    }

    pub fn small(level: Level) -> Self {
        Self { level, word: None }
    }
}

impl RenderOnce for LevelMeter {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let colors = steps(self.level, &palette).into_iter();
        let Some(word) = self.word else {
            let bar = |color| div().size(px(SMALL_BAR)).bg(color);
            return row(SMALL_GAP).flex_none().children(colors.map(bar));
        };
        let bar = |color| div().flex_1().h(px(BAR_HEIGHT)).bg(color);
        let word = TrackedText::new(
            word,
            WORD_TEXT,
            WORD_LINE,
            WORD_TRACKING,
            palette.foreground,
        )
        .family(FontFamily::Display.family())
        .weight(FontWeight::SEMIBOLD);
        row(WORD_GAP)
            .child(row(BAR_GAP).flex_1().children(colors.map(bar)))
            .child(word)
    }
}

fn steps(
    level: Level,
    palette: &Palette,
) -> [Hsla; Level::STEPS] {
    let mut steps = [palette.foreground.opacity(EMPTY_OPACITY); Level::STEPS];
    steps[..level.filled()].fill(level.color(palette));
    steps
}

fn row(gap: f32) -> Div {
    div().flex().items_center().gap(px(gap))
}

#[cfg(test)]
mod tests {
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    #[test]
    fn a_level_fills_its_steps_in_its_own_colour() {
        let palette = Palette::of(&Tokens::neutral(Mode::Light, Backing::Opaque));
        let empty = palette.foreground.opacity(EMPTY_OPACITY);
        let [low, medium, high] = [palette.level_low, palette.level_medium, palette.level_high];
        for (level, wanted) in [
            (Level::Low, [low, empty, empty]),
            (Level::Medium, [medium, medium, empty]),
            (Level::High, [high; 3]),
        ] {
            assert_eq!(steps(level, &palette), wanted, "{level:?}");
        }
    }
}
