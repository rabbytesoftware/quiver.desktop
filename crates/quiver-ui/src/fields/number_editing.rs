use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, Context, Entity, Focusable, KeyDownEvent, Subscription, Window};

use crate::fields::input::{InputEvent, InputState};
use crate::fields::number_text::{read, step_of, written, Bounds};

pub(crate) type ChangeFn = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;

pub(crate) struct NumberEditing {
    input: Entity<InputState>,
    bounds: Bounds,
    on_change: Option<ChangeFn>,
    _committed: Subscription,
}

impl NumberEditing {
    pub(crate) fn new(
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = value.map(written).unwrap_or_default();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let committed = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                this.set(this.read(cx), window, cx);
            }
        });
        Self {
            input,
            bounds: Bounds::default(),
            on_change: None,
            _committed: committed,
        }
    }

    fn read(
        &self,
        cx: &App,
    ) -> Option<f64> {
        read(self.input.read(cx).value().as_ref())
    }

    fn set(
        &mut self,
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.map(|value| self.bounds.hold(value));
        self.show(value, window, cx);
        if let Some(change) = self.on_change.clone() {
            change(value, window, cx);
        }
    }

    fn show(
        &self,
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = value.map(written).unwrap_or_default();
        if self.input.read(cx).value().as_ref() == text {
            return;
        }
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    pub(crate) fn dressed(
        &mut self,
        value: Option<f64>,
        bounds: Bounds,
        on_change: Option<ChangeFn>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        self.bounds = bounds;
        self.on_change = on_change;
        self.mirror(value, window, cx);
        self.input.clone()
    }

    fn mirror(
        &self,
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focus = self.input.read(cx).focus_handle(cx);
        if focus.contains_focused(window, cx) {
            return;
        }
        self.show(value, window, cx);
    }

    pub(crate) fn press(
        &mut self,
        event: &KeyDownEvent,
        step: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (key, modifiers) = (&event.keystroke.key, event.keystroke.modifiers);
        let Some(delta) = step_of(key, modifiers, step) else {
            return;
        };
        let shown = self.read(cx).unwrap_or_default();
        self.set(Some(shown + delta), window, cx);
        cx.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{div, Keystroke, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    type Reports = Rc<RefCell<Vec<Option<f64>>>>;

    const PERCENT: Bounds = Bounds {
        min: Some(0.0),
        max: Some(100.0),
    };

    struct Host {
        editing: Entity<NumberEditing>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            div()
        }
    }

    fn open(
        value: Option<f64>,
        cx: &mut TestAppContext,
    ) -> (Entity<NumberEditing>, Reports, &mut VisualTestContext) {
        cx.update(|cx| {
            let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
            crate::install(cx, Mode::Light, Backing::Opaque, &tokens);
        });
        let (host, cx) = cx.add_window_view(|window, cx| Host {
            editing: cx.new(|cx| NumberEditing::new(value, window, cx)),
        });
        let editing = host.read_with(cx, |host, _| host.editing.clone());
        let reports = Reports::default();
        dress(&editing, value, &reports, cx);
        (editing, reports, cx)
    }

    fn dress(
        editing: &Entity<NumberEditing>,
        value: Option<f64>,
        reports: &Reports,
        cx: &mut VisualTestContext,
    ) {
        let reports = reports.clone();
        let report: ChangeFn = Rc::new(move |value, _, _| reports.borrow_mut().push(value));
        cx.update(|window, cx| {
            editing.update(cx, |editing, cx| {
                editing.dressed(value, PERCENT, Some(report), window, cx);
            });
        });
    }

    fn shown(
        editing: &Entity<NumberEditing>,
        cx: &mut VisualTestContext,
    ) -> String {
        editing.read_with(cx, |editing, cx| editing.input.read(cx).value().to_string())
    }

    fn enter(
        editing: &Entity<NumberEditing>,
        text: &'static str,
        cx: &mut VisualTestContext,
    ) {
        cx.update(|window, cx| {
            let input = editing.read(cx).input.clone();
            input.update(cx, |input, cx| {
                input.set_value(text, window, cx);
                cx.emit(InputEvent::PressEnter { secondary: false });
            });
        });
    }

    #[gpui::test]
    fn what_is_typed_is_held_inside_the_bounds_and_reported(cx: &mut TestAppContext) {
        let (editing, reports, cx) = open(Some(50.0), cx);
        for (typed, held) in [("500", "100"), ("7.5", "7.5"), ("abc", "")] {
            enter(&editing, typed, cx);
            assert_eq!(shown(&editing, cx), held, "{typed}");
        }
        assert_eq!(*reports.borrow(), [Some(100.0), Some(7.5), None]);
    }

    #[gpui::test]
    fn an_arrow_key_steps_and_another_key_does_nothing(cx: &mut TestAppContext) {
        let (editing, reports, cx) = open(Some(98.0), cx);
        for key in ["up", "a", "shift-down"] {
            let event = KeyDownEvent {
                keystroke: Keystroke::parse(key).unwrap(),
                is_held: false,
            };
            cx.update(|window, cx| {
                editing.update(cx, |editing, cx| editing.press(&event, 5.0, window, cx));
            });
        }
        assert_eq!(*reports.borrow(), [Some(100.0), Some(50.0)]);
    }

    #[gpui::test]
    fn a_value_given_anew_is_shown_and_not_reported(cx: &mut TestAppContext) {
        let (editing, reports, cx) = open(None, cx);
        assert_eq!(shown(&editing, cx), "");
        dress(&editing, Some(12.0), &reports, cx);
        assert_eq!(shown(&editing, cx), "12");
        assert!(reports.borrow().is_empty());
    }
}
