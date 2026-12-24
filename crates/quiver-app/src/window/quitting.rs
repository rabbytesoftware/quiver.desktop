use gpui::{AnyWindowHandle, App};
use tokio::sync::mpsc::UnboundedReceiver;

pub fn quit_soon(cx: &mut App) {
    cx.spawn(async |cx| cx.update(|cx| cx.quit()).ok()).detach();
}

pub(super) fn when_closed(
    main: AnyWindowHandle,
    cx: &App,
    quit: impl Fn(&mut App) + 'static,
) {
    cx.on_window_closed(move |cx| {
        if !cx.windows().contains(&main) {
            quit(cx);
        }
    })
    .detach();
}

pub(super) fn clean_up_first(
    cx: &App,
    clean_up: impl Fn(&mut App) + 'static,
) {
    cx.on_app_quit(move |cx| {
        clean_up(cx);
        std::future::ready(())
    })
    .detach();
}

pub(super) fn when_told(
    mut told: UnboundedReceiver<()>,
    cx: &App,
    quit: impl Fn(&mut App) + 'static,
) {
    cx.spawn(async move |cx| {
        if told.recv().await.is_some() {
            cx.update(|cx| quit(cx)).ok();
        }
    })
    .detach();
}
