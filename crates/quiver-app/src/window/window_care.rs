use std::sync::Arc;

use gpui::{Context, Subscription, Window};
use quiver_platform::placement::SavedWindow;
use quiver_state::persistence::KeyValueStore;
use quiver_ui::QuiverTheme;

use super::backing::Backing;
use super::blur::blur_behind;
use super::memory;
use super::mode::tone;
use crate::services::EmbeddedPages;

pub(super) struct Kept {
    pub store: Arc<dyn KeyValueStore>,
    pub key: String,
}

pub(super) struct Upkeep {
    pub kept: Kept,
    pub backing: Backing,
    pub pages: Option<Arc<EmbeddedPages>>,
}

pub(super) struct WindowCare {
    kept: Kept,
    place: Option<SavedWindow>,
    _watching: [Subscription; 2],
}

impl WindowCare {
    pub fn new(
        upkeep: Upkeep,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let Upkeep {
            kept,
            backing,
            pages,
        } = upkeep;
        blur_behind(window, backing, tone(cx));
        let place = memory::read(kept.store.as_ref(), &kept.key);
        let mut scale = window.scale_factor();
        let moved = cx.observe_window_bounds(window, move |care, window, cx| {
            care.place = memory::after(care.place.take(), window, cx);
            if scale == window.scale_factor() {
                return;
            }
            scale = window.scale_factor();
            if let Some(pages) = &pages {
                pages.rescaled(window);
            }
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
