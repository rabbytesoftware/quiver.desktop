use gpui::{Context, SharedString};
use quiver_state::theme::{ArtCache, ArtColors, PageArt, ShownArt};

#[derive(Default)]
pub struct ArtReader {
    cache: ArtCache,
}

impl ArtReader {
    pub fn shown(
        &mut self,
        art: &PageArt,
        cx: &mut Context<Self>,
    ) -> Option<ShownArt> {
        for picture in [&art.banner, &art.icon].into_iter().flatten() {
            self.read(picture, cx);
        }
        self.cache.shown(art)
    }

    fn read(
        &mut self,
        picture: &str,
        cx: &mut Context<Self>,
    ) {
        if !self.cache.ask(picture) {
            return;
        }
        let picture = SharedString::from(picture.to_owned());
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
