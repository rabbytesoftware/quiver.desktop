use gpui::{AnyWindowHandle, App};
use tokio::sync::mpsc::UnboundedReceiver;

pub fn quit_soon(cx: &mut App) {
    cx.spawn(async |cx| cx.update(|cx| cx.quit()).ok()).detach();
}

#[cfg(target_os = "macos")]
pub(in super::super) fn end_dialogs_first() {
    if !quiver_platform::macos::end_dialogs_before_quitting() {
        log::warn!("a page's open dialog stays open when Quiver ends");
    }
}

#[cfg(not(target_os = "macos"))]
pub(in super::super) fn end_dialogs_first() {}

pub(in super::super) fn when_closed(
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

    use super::*;

    #[gpui::test]
    fn closing_the_main_window_quits_though_an_arrow_s_window_is_open(cx: &mut TestAppContext) {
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
