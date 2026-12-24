use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    canvas, App, Context, Div, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Task, Window,
};
use quiver_state::console::{Selected, TextPlace};
use quiver_ui::LinePlace;

use super::opened::Opened;
use super::{ConsoleDock, Drag};

const SCROLLS_EVERY: Duration = Duration::from_millis(32);
const CLICKS_FOR_A_WORD: usize = 2;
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

    pub(super) fn is_selecting(&self) -> bool {
        let is_dragged = self.drag.as_ref().is_some_and(Drag::is_selecting);
        is_dragged || self.controller.state.selected().is_some()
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
        let is_a_second_click = event.click_count.is_multiple_of(CLICKS_FOR_A_WORD);
        match is_a_second_click {
            _ if event.modifiers.shift => self.extend_to(at, window, cx),
            true => self.select_a_word(at, window, cx),
            false => self.begin_at(at, cx),
        }
        cx.notify();
    }

    fn begin_at(
        &mut self,
        at: Point<Pixels>,
        cx: &App,
    ) {
        let (Some(letter), Some(gap)) = (self.letter_at(at, cx), self.gap_at(at, cx)) else {
            return;
        };
        let nothing = Selected::nothing_at(gap);
        self.controller.state.select(nothing);
        self.drag = Some(Drag::beginning(at, letter, nothing));
    }

    fn extend_to(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(letter), Some(gap)) = (self.letter_at(at, cx), self.gap_at(at, cx)) else {
            return;
        };
        let pressed = self.controller.state.pressed_at();
        let origin = pressed.map_or(Selected::nothing_at(gap), Selected::where_it_began);
        self.drag = Some(Drag::selecting(at, letter, origin));
        self.select_up_to(at, cx);
        self.take_the_keyboard(window, cx);
    }

    fn select_a_word(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let first_press = self.drag.take();
        if let Some(opened) = first_press.as_ref().and_then(|press| press.opened) {
            self.put_back(opened, cx);
        }
        let pressed = first_press.map(|press| press.letter);
        let Some(letter) = pressed.or_else(|| self.letter_at(at, cx)) else {
            return;
        };
        let state = &self.controller.state;
        let Some(index) = state.index_of(letter.entry) else {
            return;
        };
        let text = self.text_of(&state.entries[index], cx).text();
        let word = Selected::word_at(letter, &text);
        self.controller.state.select(word);
        self.drag = Some(Drag::selecting(at, letter, word));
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

    fn let_go(&mut self) {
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
        let gap = self.gap_at(at, cx);
        let (Some(gap), Some(drag)) = (gap, self.drag.as_mut()) else {
            return;
        };
        if self.controller.state.pressed_at().is_none() {
            drag.origin = Selected::nothing_at(gap);
        }
        self.controller.state.select(drag.origin.reaching(gap));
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

    fn letter_at(
        &self,
        at: Point<Pixels>,
        cx: &App,
    ) -> Option<TextPlace> {
        let place = self.drawn.letter_at(self.log.inside(at))?;
        self.place_of(place, cx)
    }

    fn gap_at(
        &self,
        at: Point<Pixels>,
        cx: &App,
    ) -> Option<TextPlace> {
        let place = self.drawn.gap_at(self.log.inside(at))?;
        self.place_of(place, cx)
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
