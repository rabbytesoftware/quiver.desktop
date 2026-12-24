mod link_pace;
mod page_ask;

use std::time::Instant;

use gpui::{AnyWindowHandle, App, Keystroke};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use link_pace::LinkPace;
pub(super) use page_ask::PageAsk;

pub(super) type Asks = UnboundedSender<PageAsk>;

pub(super) fn answer(
    mut asks: UnboundedReceiver<PageAsk>,
    clock: impl Fn() -> Instant + 'static,
    cx: &App,
) {
    cx.spawn(async move |cx| {
        let mut pace = LinkPace::default();
        while let Some(ask) = asks.recv().await {
            if matches!(ask, PageAsk::OpenLink(_)) && !pace.allows(clock()) {
                continue;
            }
            cx.update(|cx| grant(ask, cx)).ok();
        }
    })
    .detach();
}

fn grant(
    ask: PageAsk,
    cx: &mut App,
) {
    match ask {
        PageAsk::OpenLink(link) => cx.open_url(&link),
        PageAsk::Press(window, chord) => press(window, chord, cx),
    }
}

fn press(
    window: AnyWindowHandle,
    chord: &str,
    cx: &mut App,
) {
    let Ok(keystroke) = Keystroke::parse(chord) else {
        return;
    };
    window
        .update(cx, |_, window, cx| {
            window.dispatch_keystroke(keystroke, cx);
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::prelude::*;
    use gpui::{actions, div, Context, FocusHandle, KeyBinding, Render, TestAppContext, Window};
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;

    actions!(asks_tests, [Pressed]);

    struct Shown {
        focus: FocusHandle,
        pressed: Rc<Cell<usize>>,
    }

    impl Render for Shown {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let pressed = self.pressed.clone();
            div()
                .track_focus(&self.focus)
                .on_action(move |_: &Pressed, _, _| pressed.set(pressed.get() + 1))
        }
    }

    fn link(to: &str) -> PageAsk {
        PageAsk::OpenLink(to.to_owned())
    }

    #[gpui::test]
    fn a_page_s_chord_reaches_its_own_window(cx: &mut TestAppContext) {
        let pressed = Rc::new(Cell::new(0));
        let counted = pressed.clone();
        cx.update(|cx| cx.bind_keys([KeyBinding::new("ctrl-w", Pressed, None)]));
        let window = cx.add_window(|window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window);
            Shown {
                focus,
                pressed: counted,
            }
        });
        let (ask, asks) = unbounded_channel();
        cx.update(|cx| answer(asks, Instant::now, cx));

        ask.send(PageAsk::Press(window.into(), "ctrl-w")).unwrap();
        cx.run_until_parked();

        assert_eq!(pressed.get(), 1);
    }

    #[gpui::test]
    fn of_two_links_at_once_only_the_first_reaches_the_browser(cx: &mut TestAppContext) {
        let (ask, asks) = unbounded_channel();
        let now = Instant::now();
        cx.update(|cx| answer(asks, move || now, cx));

        ask.send(link("https://example.com/first")).unwrap();
        ask.send(link("https://example.com/second")).unwrap();
        cx.run_until_parked();

        let opened = cx.opened_url();
        assert_eq!(opened.as_deref(), Some("https://example.com/first"));
    }
}
