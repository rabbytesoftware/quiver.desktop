use std::time::Instant;

use gpui::Context;

use crate::motion::repeated::Repeated;
use crate::spinners::dot_grid::Dots;
use crate::spinners::spinner_clock;
use crate::spinners::sprite::Sprite;
use crate::spinners::sprites;

pub(crate) struct Playback {
    sprite: Option<Sprite>,
    started: Instant,
}

impl Playback {
    pub(crate) fn start(cx: &mut Context<Self>) -> Self {
        Self {
            sprite: sprites::pick(),
            started: spinner_clock::aligned_now(cx),
        }
    }

    pub(crate) fn frame(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Dots {
        let Some(sprite) = &self.sprite else {
            return Dots::default();
        };
        let elapsed = cx.background_executor().now() - self.started;
        spinner_clock::wake(Repeated::Spinner, cx.entity_id(), cx);
        sprite.frame_at(elapsed)
    }
}
