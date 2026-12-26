use std::rc::Rc;

use gpui::{MouseButton, MouseDownEvent, MouseMoveEvent, Window};

use super::WindowPull;

const ZOOMS: usize = 2;

type Pull = Rc<dyn Fn(WindowPull, &mut Window)>;

pub struct WindowGrip {
    pull: Pull,
    is_held: bool,
}

impl Default for WindowGrip {
    fn default() -> Self {
        Self::pulling(WindowPull::carry_out)
    }
}

impl WindowGrip {
    pub fn pulling(pull: impl Fn(WindowPull, &mut Window) + 'static) -> Self {
        Self {
            pull: Rc::new(pull),
            is_held: false,
        }
    }

    pub fn let_go(&mut self) {
        self.is_held = false;
    }

    pub fn press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
    ) {
        if window.default_prevented() {
            return;
        }
        if event.click_count == ZOOMS {
            return (self.pull)(WindowPull::Zoom, window);
        }
        self.is_held = true;
    }

    pub fn travel(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
    ) {
        let is_held = std::mem::take(&mut self.is_held);
        if is_held && event.pressed_button == Some(MouseButton::Left) {
            (self.pull)(WindowPull::Move, window);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Modifiers, TestAppContext};

    use super::*;

    fn down(click_count: usize) -> MouseDownEvent {
        MouseDownEvent {
            click_count,
            ..MouseDownEvent::default()
        }
    }

    fn moved(pressed_button: Option<MouseButton>) -> MouseMoveEvent {
        MouseMoveEvent {
            position: gpui::Point::default(),
            pressed_button,
            modifiers: Modifiers::none(),
        }
    }

    #[gpui::test]
    fn a_press_moves_the_window_once_it_travels_and_a_second_click_zooms(cx: &mut TestAppContext) {
        let pulls: Rc<RefCell<Vec<WindowPull>>> = Rc::default();
        let seen = pulls.clone();
        let mut grip = WindowGrip::pulling(move |pull, _| seen.borrow_mut().push(pull));
        let held = moved(Some(MouseButton::Left));
        let cx = cx.add_empty_window();
        cx.simulate_event(moved(None));
        cx.update(|window, _| {
            grip.press(&down(1), window);
            grip.travel(&held, window);
            grip.travel(&held, window);
            grip.press(&down(1), window);
            grip.travel(&moved(None), window);
            grip.travel(&held, window);
            grip.press(&down(1), window);
            grip.let_go();
            grip.travel(&held, window);
            grip.press(&down(2), window);
            grip.travel(&held, window);
            window.prevent_default();
            grip.press(&down(1), window);
            grip.travel(&held, window);
        });
        assert_eq!(pulls.take(), [WindowPull::Move, WindowPull::Zoom]);
    }
}
