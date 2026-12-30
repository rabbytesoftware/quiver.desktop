use gpui::App;
use quiver_platform::behind_windows::GlassWatch;
use tokio::sync::mpsc::unbounded_channel;

use super::Behind;

pub fn follow_the_glass(cx: &App) {
    let (told, mut changes) = unbounded_channel();
    let watch = GlassWatch::told_to(move |glass| {
        if told.send(glass).is_err() {
            log::debug!("nobody asks any more what is behind the windows");
        }
    });
    let watch = watch.inspect_err(|error| log::warn!("{error}")).ok();
    cx.spawn(async move |cx| {
        let _watch = watch;
        while let Some(glass) = changes.recv().await {
            if cx.update(|cx| Behind::hear(glass, cx)).is_err() {
                return;
            }
        }
    })
    .detach();
}
