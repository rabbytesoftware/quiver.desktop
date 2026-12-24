use std::future::Future;
use std::time::Duration;

use gpui::{AnyWindowHandle, App};
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::timeout;

use super::open_windows::close_all;
use crate::model::app_model;
use crate::services::PagesGone;

pub(in super::super) const LONGEST_WAIT_FOR_PAGES: Duration = Duration::from_secs(3);

pub fn quit_soon(cx: &mut App) {
    let services = app_model(cx).read(cx).services.clone();
    let ending = services.handle().clone().spawn(async move {
        services.shutdown_async().await;
    });
    leave_after(ending, |cx| cx.quit(), cx);
}

fn leave_after(
    ending: impl Future + 'static,
    leave: impl FnOnce(&mut App) + 'static,
    cx: &App,
) {
    cx.spawn(async move |cx| {
        end_dialogs_now();
        cx.update(close_all).ok();
        ending.await;
        cx.update(leave).ok();
    })
    .detach();
}

pub(in super::super) fn wait_for_pages(
    gone: PagesGone,
    limit: Duration,
    runtime: &Handle,
) {
    let waited = runtime.block_on(async { timeout(limit, gone).await });
    if waited.is_err() {
        log::warn!("Quiver quits though the page of an arrow or its files aren't done yet");
    }
}

#[cfg(target_os = "macos")]
pub(in super::super) fn prepare_dialogs_for_quitting() {
    if !quiver_platform::macos::end_dialogs_before_quitting() {
        log::warn!("a page's open dialog stays open when Quiver ends");
    }
}

#[cfg(not(target_os = "macos"))]
pub(in super::super) fn prepare_dialogs_for_quitting() {}

#[cfg(target_os = "macos")]
fn end_dialogs_now() {
    quiver_platform::macos::end_every_dialog();
}

#[cfg(not(target_os = "macos"))]
fn end_dialogs_now() {}

pub(in super::super) fn when_closed(
    main: AnyWindowHandle,
    cx: &App,
    quit: impl FnOnce(&mut App) + 'static,
) {
    let mut quit = Some(quit);
    cx.on_window_closed(move |cx| {
        if cx.windows().contains(&main) {
            return;
        }
        if let Some(quit) = quit.take() {
            quit(cx);
        }
    })
    .detach();
}

pub(in super::super) fn clean_up_first(
    cx: &App,
    clean_up: impl Fn(&mut App) + 'static,
) {
    cx.on_app_quit(move |cx| {
        clean_up(cx);
        std::future::ready(())
    })
    .detach();
}

pub(in super::super) fn when_told(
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

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    #[cfg(target_os = "linux")]
    use std::sync::{Arc, Mutex};

    #[cfg(target_os = "linux")]
    use gpui::{AppContext as _, WindowOptions};
    use gpui::{Empty, TestAppContext};
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::sync::oneshot;

    use super::*;

    #[gpui::test]
    fn closing_the_main_window_quits_once_though_an_arrow_s_window_is_open(
        cx: &mut TestAppContext
    ) {
        let main = cx.add_window(|_, _| Empty).into();
        let arrow = cx.add_window(|_, _| Empty);
        let other = cx.add_window(|_, _| Empty);
        let quits = Rc::new(Cell::new(0));
        let counted = quits.clone();
        cx.update(|cx| {
            when_closed(main, cx, move |_| counted.set(counted.get() + 1));
        });

        arrow
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
        assert_eq!(quits.get(), 0);

        main.update(cx, |_, window, _| window.remove_window())
            .unwrap();
        assert_eq!(quits.get(), 1);
        assert!(other.update(cx, |_, _, _| ()).is_ok());

        other
            .update(cx, |_, window, _| window.remove_window())
            .unwrap();
        assert_eq!(quits.get(), 1);
    }

    #[gpui::test]
    async fn the_windows_are_gone_before_what_ends_quiver_has_ended(cx: &mut TestAppContext) {
        cx.add_window(|_, _| Empty);
        let (end, ending) = oneshot::channel::<()>();
        let (tell, left) = oneshot::channel();
        cx.update(|cx| leave_after(ending, |_| tell.send(()).unwrap(), cx));
        cx.run_until_parked();
        assert_eq!(cx.windows().len(), 0);
        assert!(!end.is_closed(), "it is still waited for");

        end.send(()).unwrap();
        left.await.unwrap();
    }

    #[test]
    fn the_pages_are_waited_for_but_not_for_ever() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let (gone, page) = oneshot::channel::<()>();
        let done = Rc::new(Cell::new(false));
        let told = done.clone();
        let pages = Box::pin(async move {
            page.await.unwrap();
            told.set(true);
        });
        runtime.spawn(async { gone.send(()).unwrap() });
        wait_for_pages(pages, Duration::MAX, runtime.handle());
        assert!(done.get());
        let hangs = Box::pin(std::future::pending());
        wait_for_pages(hangs, Duration::ZERO, runtime.handle());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_pages_are_waited_for_though_the_last_window_ended_the_loop() {
        crate::display::use_x11();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (loop_s, clean_up, on) = (seen.clone(), seen.clone(), runtime.handle().clone());
        gpui::Application::new().run(move |cx| {
            cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty))
                .unwrap();
            clean_up_first(cx, move |_| {
                let done = clean_up.clone();
                let gone = async move { done.lock().unwrap().push("the pages are gone") };
                wait_for_pages(Box::pin(gone), LONGEST_WAIT_FOR_PAGES, &on);
            });
            let ending = std::future::pending::<()>();
            leave_after(ending, |_| {}, cx);
        });
        loop_s.lock().unwrap().push("Quiver ends");
        assert_eq!(*seen.lock().unwrap(), ["the pages are gone", "Quiver ends"]);
    }

    #[gpui::test]
    fn a_termination_signal_quits(cx: &mut TestAppContext) {
        let (tell, told) = unbounded_channel();
        let quits = Rc::new(Cell::new(0));
        let counted = quits.clone();
        cx.update(|cx| when_told(told, cx, move |_| counted.set(counted.get() + 1)));
        cx.run_until_parked();
        assert_eq!(quits.get(), 0);

        tell.send(()).unwrap();
        cx.run_until_parked();
        assert_eq!(quits.get(), 1);
    }

    #[gpui::test]
    fn the_clean_up_has_ended_when_quitting_returns(cx: &mut TestAppContext) {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let cleaned = seen.clone();
        cx.update(|cx| clean_up_first(cx, move |_| cleaned.borrow_mut().push("clean up")));

        cx.update(|cx| cx.shutdown());
        seen.borrow_mut().push("quit");

        assert_eq!(*seen.borrow(), ["clean up", "quit"]);
    }
}
