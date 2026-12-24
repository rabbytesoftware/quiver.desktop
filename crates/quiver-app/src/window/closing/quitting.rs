use std::future::Future;
use std::time::Duration;

use gpui::{AnyWindowHandle, App, Task};
use tokio::sync::mpsc::UnboundedReceiver;

use super::open_windows::close_all;
use crate::model::app_model;
use crate::services::PagesGone;

const LONGEST_WAIT_FOR_PAGES: Duration = Duration::from_secs(3);

pub fn quit_soon(cx: &mut App) {
    let services = app_model(cx).read(cx).services.clone();
    let pages = services.pages.clone();
    let ending = services.handle().clone().spawn(async move {
        services.shutdown_async().await;
    });
    leave_after(
        ending,
        move || pages?.all_gone_and_their_files_done(),
        |cx| cx.quit(),
        cx,
    );
}

fn leave_after(
    ending: impl Future + 'static,
    pages_gone: impl FnOnce() -> Option<PagesGone> + 'static,
    leave: impl FnOnce(&mut App) + 'static,
    cx: &App,
) {
    cx.spawn(async move |cx| {
        end_dialogs_now();
        cx.update(close_all).ok();
        let limit = cx.background_executor().timer(LONGEST_WAIT_FOR_PAGES);
        wait_for_pages(pages_gone(), limit).await;
        ending.await;
        cx.update(leave).ok();
    })
    .detach();
}

async fn wait_for_pages(
    gone: Option<PagesGone>,
    limit: Task<()>,
) {
    let Some(gone) = gone else {
        return;
    };
    tokio::select! {
        () = gone => {}
        () = limit => log::warn!("Quiver quits though the page of an arrow isn't gone yet"),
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
        cx.update(|cx| leave_after(ending, || None, |_| tell.send(()).unwrap(), cx));
        cx.run_until_parked();
        assert_eq!(cx.windows().len(), 0);
        assert!(!end.is_closed(), "it is still waited for");

        end.send(()).unwrap();
        left.await.unwrap();
    }

    #[gpui::test]
    fn quitting_waits_for_the_pages_but_not_for_ever(cx: &mut TestAppContext) {
        for hangs in [false, true] {
            let left = Rc::new(Cell::new(false));
            let (told, (gone, page)) = (left.clone(), oneshot::channel::<()>());
            let pages_gone = move || -> Option<PagesGone> {
                Some(Box::pin(async move {
                    page.await.ok();
                }))
            };
            let ending = std::future::ready(());
            cx.update(|cx| leave_after(ending, pages_gone, move |_| told.set(true), cx));
            cx.run_until_parked();
            assert!(!left.get());
            if hangs {
                cx.executor().advance_clock(LONGEST_WAIT_FOR_PAGES);
            } else {
                gone.send(()).unwrap();
            }
            cx.run_until_parked();
            assert!(left.get());
        }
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
