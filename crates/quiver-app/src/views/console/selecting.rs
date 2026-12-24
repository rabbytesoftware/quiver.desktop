use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    canvas, App, Context, Div, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Task, Window,
};
use quiver_state::console::{Selected, Step, TextPlace};
use quiver_ui::LinePlace;

use super::opened::Opened;
use super::pressed::Pressed;
use super::{ConsoleDock, Drag};

const SCROLLS_EVERY: Duration = Duration::from_millis(32);
const PART_OF_THE_WAY: f32 = 0.25;

impl ConsoleDock {
    pub(super) fn with_pointer(
        &self,
        log: Div,
        cx: &Context<Self>,
    ) -> Div {
        let dock = cx.entity();
        let pointer = canvas(
            |_, _, _| (),
            move |_, (), window, _| follow_the_pointer(&dock, window),
        );
        log.on_mouse_down(MouseButton::Left, cx.listener(Self::press_the_log))
            .child(pointer.absolute().size_0())
    }

    pub(super) fn selected(
        &self,
        cx: &App,
    ) -> Option<Selected> {
        let state = &self.controller.state;
        state.selected(|entry| self.text_of(entry, cx))
    }

    pub(super) fn is_selecting(&self) -> bool {
        let is_dragged = self.drag.as_ref().is_some_and(Drag::is_selecting);
        is_dragged || self.shown_selection.is_some()
    }

    pub(super) fn press_line(
        &mut self,
        entry: u64,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag.as_mut().filter(|drag| drag.is_a_click) else {
            return;
        };
        let head = self.log.head(&self.controller.state);
        drag.opened = Some(Opened {
            line: entry,
            before: self.controller.state.expanded_id,
            head,
        });
        self.open_line(entry, cx);
    }

    fn press_the_log(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = event.position;
        let was_pressed_here = self.drag.as_ref().is_some_and(|drag| drag.began_at(at));
        match event.click_count {
            _ if event.modifiers.shift => self.extend_to(at, window, cx),
            2 if was_pressed_here => self.select_a(Step::Words, at, window, cx),
            3.. if was_pressed_here => self.select_a(Step::Lines, at, window, cx),
            _ => self.begin_at(at, cx),
        }
        cx.notify();
    }

    fn begin_at(
        &mut self,
        at: Point<Pixels>,
        cx: &App,
    ) {
        self.drag = Some(Drag::beginning(at, self.pressed_at(at, cx)));
        self.controller.state.select_nothing();
        self.select_up_to(at, cx);
    }

    fn extend_to(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.drag = Some(Drag::selecting(at, self.pressed_at(at, cx)));
        self.select_up_to(at, cx);
        self.take_the_keyboard(window, cx);
    }

    fn select_a(
        &mut self,
        step: Step,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(before) = self.drag.take() else {
            return;
        };
        if let Some(opened) = before.opened {
            self.put_back(opened, cx);
        }
        let pressed = before.pressed;
        self.drag = Some(Drag::selecting(at, pressed));
        self.controller.state.select_nothing();
        let unit = pressed
            .place(step)
            .and_then(|place| self.unit_of(place, step, cx));
        let nothing = pressed.nearest.map(Selected::nothing_at);
        let Some(origin) = unit.or(nothing) else {
            return;
        };
        self.controller.state.select(origin, step);
        self.take_the_keyboard(window, cx);
    }

    fn drag_to(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag.as_mut().filter(|drag| drag.is_held) else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            return self.let_go();
        }
        let was_selecting = drag.is_selecting();
        drag.move_to(event.position);
        if !drag.is_selecting() {
            return;
        }
        if !was_selecting {
            self.take_the_keyboard(window, cx);
        }
        self.select_up_to(event.position, cx);
        self.scroll_past_the_edge(cx);
        cx.notify();
    }

    fn end_at(
        &mut self,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        if self.drag.as_ref().is_some_and(Drag::is_selecting) {
            self.select_up_to(at, cx);
            cx.notify();
        }
        self.let_go();
    }

    pub(super) fn let_go(&mut self) {
        if let Some(drag) = &mut self.drag {
            drag.is_held = false;
            drag.scrolling = None;
        }
    }

    fn select_up_to(
        &mut self,
        at: Point<Pixels>,
        cx: &App,
    ) {
        let step = self.controller.state.step().unwrap_or(Step::Letters);
        self.begin_with_a_whole(step, cx);
        let at = self.log.inside(at);
        let letter = match step {
            Step::Words => self.drawn.letter_in_the_nearest_line(at),
            Step::Letters | Step::Lines => None,
        };
        let place = letter.or_else(|| self.drawn.nearest_gap(at));
        let place = place.and_then(|place| self.place_of(place, cx));
        let Some(other) = place.and_then(|place| self.unit_of(place, step, cx)) else {
            return;
        };
        self.controller.state.select_up_to(other, step);
    }

    fn begin_with_a_whole(
        &mut self,
        step: Step,
        cx: &App,
    ) {
        let begins_at = self.controller.state.empty_origin();
        if let Some(whole) = begins_at.and_then(|place| self.unit_of(place, step, cx)) {
            self.controller.state.select(whole, step);
        }
    }

    fn scroll_past_the_edge(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag.as_mut().filter(|drag| drag.is_held) else {
            return;
        };
        if self.log.past_the_edge(drag.at.y).is_none() {
            drag.scrolling = None;
            return;
        }
        if drag.scrolling.is_none() {
            drag.scrolling = Some(scroll_soon(cx));
        }
    }

    fn scroll_a_part(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let at = drag.at;
        drag.scrolling = None;
        self.select_up_to(at, cx);
        if let Some(past) = self.log.past_the_edge(at.y) {
            self.log.move_by(past * PART_OF_THE_WAY);
        }
        self.scroll_past_the_edge(cx);
        cx.notify();
    }

    fn take_the_keyboard(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.input.update(cx, |input, cx| {
            let caret = input.cursor_position();
            input.set_cursor_position(caret, window, cx);
        });
    }

    fn pressed_at(
        &self,
        at: Point<Pixels>,
        cx: &App,
    ) -> Pressed {
        let letter = self.drawn.letter_at(at);
        let line = self.drawn.gap_on_a_line(at);
        let nearest = self.drawn.nearest_gap(self.log.inside(at));
        Pressed {
            letter: letter.and_then(|place| self.place_of(place, cx)),
            line: line.and_then(|place| self.place_of(place, cx)),
            nearest: nearest.and_then(|place| self.place_of(place, cx)),
        }
    }

    fn unit_of(
        &self,
        place: TextPlace,
        step: Step,
        cx: &App,
    ) -> Option<Selected> {
        let state = &self.controller.state;
        let entry = &state.entries[state.index_of(place.entry)?];
        Some(Selected::of(place, step, &self.text_of(entry, cx).text()))
    }

    fn place_of(
        &self,
        place: LinePlace,
        cx: &App,
    ) -> Option<TextPlace> {
        let state = &self.controller.state;
        let entry = &state.entries[state.index_of(place.line)?];
        let at = self
            .text_of(entry, cx)
            .place_of(place.piece, place.letter)?;
        Some(TextPlace {
            entry: place.line,
            at,
        })
    }
}

fn follow_the_pointer(
    dock: &Entity<ConsoleDock>,
    window: &mut Window,
) {
    let (moved, let_go) = (dock.clone(), dock.clone());
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase.capture() {
            moved.update(cx, |dock, cx| dock.drag_to(event, window, cx));
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase.capture() && event.button == MouseButton::Left {
            let_go.update(cx, |dock, cx| dock.end_at(event.position, cx));
        }
    });
}

fn scroll_soon(cx: &Context<ConsoleDock>) -> Task<()> {
    let elapsed = cx.background_executor().timer(SCROLLS_EVERY);
    cx.spawn(async move |dock, cx| {
        elapsed.await;
        if dock.update(cx, ConsoleDock::scroll_a_part).is_err() {
            log::debug!("the console was gone before its log scrolled");
        }
    })
}
