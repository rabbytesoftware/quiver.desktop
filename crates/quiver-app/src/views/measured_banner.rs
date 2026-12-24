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
    pub fn follow(
        &mut self,
        url: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Option<Surface> {
        let url = url.filter(|url| !url.is_empty());
        if self.url.as_deref() == url {
            return self.surface;
        }
        self.url = url.map(str::to_owned);
        self.surface = None;
        self.reading = self.url.clone().map(|url| {
            let read = measured(url, Surface::of, cx);
            cx.spawn(async move |banner, cx| {
                let surface = read.await.flatten();
                banner
                    .update(cx, |banner, cx| {
                        banner.surface = surface;
                        cx.notify();
                    })
                    .ok();
            })
        });
        None
    }
}
