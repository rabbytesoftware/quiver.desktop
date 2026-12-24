use std::sync::Arc;

use gpui::{Context, Subscription, Window};
use quiver_platform::placement::SavedWindow;
use quiver_state::persistence::KeyValueStore;
use quiver_ui::QuiverTheme;

use super::backing::Backing;
use super::blur::blur_behind;
use super::memory;
use super::mode::tone;

pub(super) struct Kept {
    pub store: Arc<dyn KeyValueStore>,
    pub key: String,
}

pub(super) struct WindowCare {
    kept: Kept,
    place: Option<SavedWindow>,
    _watching: [Subscription; 2],
}

impl WindowCare {
    pub fn new(
        kept: Kept,
        backing: Backing,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        blur_behind(window, backing, tone(cx));
        let place = memory::read(kept.store.as_ref(), &kept.key);
        let moved = cx.observe_window_bounds(window, |care, window, cx| {
            care.place = memory::after(care.place.take(), window, cx);
        });
        let recoloured = cx.observe_global_in::<QuiverTheme>(window, move |_, window, cx| {
            blur_behind(window, backing, tone(cx));
        });
        Self {
            kept,
            place,
            _watching: [moved, recoloured],
        }
    }

    pub fn remember(&self) {
        if let Some(place) = &self.place {
            memory::write(self.kept.store.as_ref(), &self.kept.key, place);
        }
    }
}
