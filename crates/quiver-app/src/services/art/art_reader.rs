use gpui::{Context, SharedString};
use quiver_state::theme::{ArtCache, ArtColors, NamedArt, ShownArt};

#[derive(Default)]
pub struct ArtReader {
    cache: ArtCache,
}

impl ArtReader {
    pub fn look_at(
        &mut self,
        named: &NamedArt,
        cx: &mut Context<Self>,
    ) {
        self.cache.remember_opened(named);
        for picture in self.cache.unread(named) {
            self.cache.mark_asked(&picture);
            self.read(picture.into(), cx);
        }
    }

    pub fn shown(
        &self,
        named: &NamedArt,
    ) -> Option<ShownArt> {
        self.cache.shown(named)
    }

    pub fn forget_failed(&mut self) {
        self.cache.forget_failed();
    }

    fn read(
        &self,
        picture: SharedString,
        cx: &mut Context<Self>,
    ) {
        let measuring = quiver_ui::measured(picture.clone(), ArtColors::of, cx);
        cx.spawn(async move |reader, cx| {
            let measured = measuring.await;
            let kept = reader.update(cx, |reader, cx| {
                reader.cache.keep(&picture, measured);
                cx.notify();
            });
            if kept.is_err() {
                log::debug!("the window closed before {picture} was measured");
            }
        })
        .detach();
    }
}
