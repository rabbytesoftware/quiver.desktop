use gpui::{Context, SharedString};
use quiver_state::theme::{ArtCache, ArtColors, NamedArt, ShownArt};

#[derive(Default)]
pub struct ArtReader {
    cache: ArtCache,
}

impl ArtReader {
    pub fn shown(
        &mut self,
        named: &NamedArt,
        cx: &mut Context<Self>,
    ) -> Option<ShownArt> {
        for picture in self.cache.ask(named) {
            self.read(picture.into(), cx);
        }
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
