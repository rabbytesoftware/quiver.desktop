use gpui::{Context, Task};
use quiver_theme::art::Surface;
use quiver_ui::measured;

#[derive(Default)]
pub struct MeasuredBanner {
    url: Option<String>,
    surface: Option<Surface>,
    reading: Option<Task<()>>,
}

impl MeasuredBanner {
    pub fn surface(&self) -> Option<Surface> {
        self.surface
    }

    pub fn follow(
        &mut self,
        url: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let url = url.filter(|url| !url.is_empty());
        if self.url.as_deref() == url {
            return;
        }
        self.url = url.map(str::to_owned);
        self.surface = None;
        self.reading = self.url.clone().map(|url| Self::read(url, cx));
        cx.notify();
    }

    fn read(
        url: String,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let read = measured(url, Surface::of, cx);
        cx.spawn(async move |banner, cx| {
            let surface = read.await.flatten();
            let told = banner.update(cx, |banner, cx| {
                banner.surface = surface;
                cx.notify();
            });
            if told.is_err() {
                log::debug!("the page closed before its banner was read");
            }
        })
    }
}
