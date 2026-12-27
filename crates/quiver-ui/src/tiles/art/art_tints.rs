use std::rc::Rc;

use gpui::{App, Global};
use quiver_theme::Tint;

use crate::tiles::art::asked_tint::AskedTint;

type Answer = Rc<dyn Fn(AskedTint, &mut App) -> Tint>;

pub struct ArtTints(Answer);

impl Global for ArtTints {}

impl ArtTints {
    pub fn install(
        answer: impl Fn(AskedTint, &mut App) -> Tint + 'static,
        cx: &mut App,
    ) {
        cx.set_global(Self(Rc::new(answer)));
    }

    pub(crate) fn answer(
        asked: AskedTint,
        cx: &mut App,
    ) -> Tint {
        let Some(Self(answer)) = cx.try_global::<Self>() else {
            return Tint::of_hue(asked.hue);
        };
        Rc::clone(answer)(asked, cx)
    }
}
