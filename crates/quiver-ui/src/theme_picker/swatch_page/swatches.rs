use std::sync::Arc;
use std::time::Duration;

use crate::motion::cubic_bezier::CubicBezier;
use crate::motion::easing::Easing;
use crate::motion::glide::Glide;
use crate::motion::moment::Moment;
use crate::motion::pace::Pace;
use gpui::RenderImage;
use quiver_theme::gradient::pages;

use crate::theme_picker::controls::button_state::ButtonState;
use crate::theme_picker::swatch_page::page_turn::PageTurn;
use crate::theme_picker::swatch_page::swatch_art::SwatchArt;

const SLIDE: Pace = Pace {
    span: Duration::from_millis(300),
    curve: Easing::Bezier(CubicBezier::EASE),
};

#[derive(Debug)]
pub(crate) struct Swatches {
    pub(super) page: usize,
    pub(super) slide: Glide,
    pub(super) art: SwatchArt,
}

impl Swatches {
    pub(crate) fn on_the_first_page() -> Self {
        Self {
            page: 0,
            slide: Glide::resting(0.0),
            art: SwatchArt::default(),
        }
    }

    pub(crate) fn is_running(
        &self,
        now: Moment,
    ) -> bool {
        self.slide.is_running(now)
    }

    pub(crate) fn drawn(&self) -> impl Iterator<Item = Arc<RenderImage>> {
        self.art.drawn()
    }

    pub(super) fn turn(
        &mut self,
        turn: PageTurn,
        now: Moment,
    ) {
        self.page = turn.land(self.page, pages().len());
        self.slide.go_to(offset(self.page), SLIDE, now);
    }

    pub(super) fn caret_state(
        &self,
        turn: PageTurn,
    ) -> ButtonState {
        if turn.land(self.page, pages().len()) == self.page {
            return ButtonState::Disabled;
        }
        ButtonState::Ready
    }
}

fn offset(page: usize) -> f32 {
    f32::from(u16::try_from(page).unwrap_or(u16::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_starts_on_the_first_page() {
        let swatches = Swatches::on_the_first_page();
        assert_eq!(swatches.caret_state(PageTurn::Back), ButtonState::Disabled);
        assert_eq!(swatches.caret_state(PageTurn::Forward), ButtonState::Ready);
    }
}
