use gpui::{point, px, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point};

use super::rig::Rig;

const IN_A_ROW: f32 = 8.0;

impl Rig<'_> {
    pub(super) fn on_line(
        &self,
        index: usize,
        x: f32,
    ) -> Point<Pixels> {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let line = list.bounds_for_item(index).unwrap();
        point(px(x), line.bottom() - px(IN_A_ROW))
    }

    pub(super) fn past_the_foot(
        &self,
        by: f32,
    ) -> Point<Pixels> {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        list.viewport_bounds().bottom_right() + point(px(0.0), px(by))
    }

    pub(super) fn above_the_log(
        &self,
        by: f32,
    ) -> Point<Pixels> {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        list.viewport_bounds().origin - point(px(0.0), px(by))
    }

    pub(super) fn hold(
        &mut self,
        at: Point<Pixels>,
    ) {
        self.press(at, 1, Modifiers::none());
    }

    pub(super) fn press(
        &mut self,
        position: Point<Pixels>,
        click_count: usize,
        modifiers: Modifiers,
    ) {
        self.cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count,
            first_mouse: false,
        });
        self.cx.run_until_parked();
    }

    pub(super) fn pull(
        &mut self,
        to: Point<Pixels>,
    ) {
        self.cx
            .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub(super) fn let_go(
        &mut self,
        position: Point<Pixels>,
        click_count: usize,
    ) {
        self.cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count,
        });
        self.cx.run_until_parked();
    }

    pub(super) fn drag(
        &mut self,
        from: Point<Pixels>,
        to: Point<Pixels>,
    ) {
        self.hold(from);
        self.pull(to);
        self.let_go(to, 1);
    }

    pub(super) fn click_again(
        &mut self,
        at: Point<Pixels>,
    ) {
        for click_count in [1, 2] {
            self.press(at, click_count, Modifiers::none());
            self.let_go(at, click_count);
        }
    }

    pub(super) fn copied(&mut self) -> Option<String> {
        let copied = self.cx.read_from_clipboard()?;
        copied.text()
    }

    pub(super) fn expanded(&self) -> Option<u64> {
        self.dock
            .read_with(self.cx, |dock, _| dock.controller.state.expanded_id)
    }

    pub(super) fn has_a_selection(&self) -> bool {
        self.dock.read_with(self.cx, |dock, _| {
            dock.controller.state.selected().is_some()
        })
    }
}
