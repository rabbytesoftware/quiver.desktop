use std::time::Duration;

use gpui::{App, Window};

use crate::console::panel::console_card::ConsoleCard;
use crate::console::panel::console_panel::ConsolePanel;
use crate::console::panel::console_stage::ConsoleStage;
use crate::motion::glide::Glide;
use crate::motion::moment::Moment;

const AWAY: f32 = 0.0;
const THERE: f32 = 1.0;

pub struct ConsoleWay {
    shown: Glide,
    is_open: bool,
}

impl Default for ConsoleWay {
    fn default() -> Self {
        Self {
            shown: Glide::resting(AWAY),
            is_open: false,
        }
    }
}

impl ConsoleWay {
    pub const WHOLE_HEIGHT: Duration = Duration::from_millis(333);

    pub fn go(
        &mut self,
        is_open: bool,
        card: &ConsoleCard,
        cx: &App,
    ) {
        self.set_out(is_open, card, Moment::of(cx));
    }

    pub fn stage(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<ConsoleStage> {
        let now = Moment::of(cx);
        if self.shown.is_running(now) {
            window.request_animation_frame();
        }
        self.stage_at(now)
    }

    fn set_out(
        &mut self,
        is_open: bool,
        card: &ConsoleCard,
        now: Moment,
    ) {
        let target = match is_open {
            true => THERE,
            false => AWAY,
        };
        let part = card.console_height().to_f64() / f64::from(ConsolePanel::HEIGHT);
        self.is_open = is_open;
        self.shown
            .travel_to(target, Self::WHOLE_HEIGHT.mul_f64(part), now);
    }

    fn stage_at(
        &self,
        now: Moment,
    ) -> Option<ConsoleStage> {
        if !self.is_open && !self.shown.is_running(now) {
            return None;
        }
        Some(ConsoleStage {
            shown: self.shown.value(now),
            is_leaving: !self.is_open,
        })
    }
}

#[cfg(test)]
mod tests;
