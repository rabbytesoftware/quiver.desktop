use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    point, px, size, Entity, Focusable, Modifiers, ScrollDelta, ScrollHandle, ScrollWheelEvent,
    TestAppContext, TouchPhase, VisualTestContext,
};
use quiver_state::console::{ConsoleEffect, ConsoleEntry, NewEntry, TimerKind, FLUSH_MS};
use quiver_state::settings::RemoteControl;
use quiver_theme::Mode;
use quiver_ui::{ConsoleStage, ConsoleWay};

use super::page::Page;
use crate::demo::testing::demo_app;
use crate::model::AppModel;
use crate::views::console::ConsoleDock;
use crate::views::starting::testing::wait_for;
use crate::window::testing::{rooted, wear};

pub(super) const NOW: i64 = 1_791_711_005_000;
const WIDTH: f32 = 900.0;
const HEIGHT: f32 = 800.0;

pub(super) struct Rig<'a> {
    pub(super) app: Entity<AppModel>,
    pub(super) dock: Entity<ConsoleDock>,
    pub(super) page: Entity<Page>,
    pub(super) cx: &'a mut VisualTestContext,
}

impl<'a> Rig<'a> {
    pub(super) async fn new(cx: &'a mut TestAppContext) -> Self {
        let app = demo_app(cx).await;
        cx.update(|cx| wear(cx, Mode::Light));
        Self::of(app, cx)
    }

    pub(super) fn of(
        app: Entity<AppModel>,
        cx: &'a mut TestAppContext,
    ) -> Self {
        cx.update(crate::menu::install);
        let model = app.clone();
        let (page, cx) = rooted(cx, move |window, cx| Page {
            dock: cx.new(|cx| ConsoleDock::by_the_clock(model, Rc::new(|| NOW), window, cx)),
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
        });
        cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        cx.update(|window, _| window.activate_window());
        let dock = page.read_with(cx, |page, _| page.dock.clone());
        Self {
            app,
            dock,
            page,
            cx,
        }
    }

    pub(super) fn go_to_another_host(&mut self) {
        self.app.update(self.cx, |model, _| {
            model.remote_control = RemoteControl::On;
            let connections = &model.services.connections;
            connections.set_from_event(connections.snapshot().connections, "mock-home-lab");
        });
        self.cx.run_until_parked();
    }

    pub(super) fn open(&mut self) {
        self.press_for_the_console(true);
        self.cx.executor().advance_clock(ConsoleWay::WHOLE_HEIGHT);
        self.draw();
    }

    pub(super) fn press_for_the_console(
        &mut self,
        is_wanted: bool,
    ) {
        self.app.update(self.cx, |model, cx| {
            model.set_console_open(is_wanted, cx);
        });
        self.cx.run_until_parked();
    }

    pub(super) fn draw(&mut self) {
        self.dock.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
    }

    pub(super) fn stage(&mut self) -> Option<ConsoleStage> {
        let dock = self.dock.clone();
        self.cx
            .update(|window, cx| dock.read(cx).way.stage(window, cx))
    }

    pub(super) fn foot_of_the_log(&self) -> f32 {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        f32::from(list.viewport_bounds().bottom())
    }

    pub(super) fn says(
        &mut self,
        entries: Vec<NewEntry>,
    ) {
        self.dock.update(self.cx, |dock, cx| {
            dock.controller.state.push(entries);
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    pub(super) fn write(
        &mut self,
        text: &str,
    ) {
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    pub(super) fn written(&self) -> String {
        self.dock
            .read_with(self.cx, |dock, cx| dock.input.read(cx).value().to_string())
    }

    pub(super) fn has_keyboard(&mut self) -> bool {
        let input = self
            .dock
            .read_with(self.cx, |dock, cx| dock.input.read(cx).focus_handle(cx));
        self.cx.update(|window, _| input.is_focused(window))
    }

    pub(super) fn newest(&self) -> NewEntry {
        self.dock.read_with(self.cx, |dock, _| {
            dock.controller.state.entries.last().unwrap().body.clone()
        })
    }

    pub(super) fn count(&self) -> usize {
        self.dock
            .read_with(self.cx, |dock, _| dock.controller.state.entries.len())
    }

    pub(super) fn height_of(
        &self,
        index: usize,
    ) -> Option<f32> {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        list.bounds_for_item(index)
            .map(|bounds| f32::from(bounds.size.height))
    }

    pub(super) fn first_shown(&self) -> usize {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        list.logical_scroll_top().item_ix
    }

    pub(super) fn is_at_newest(&self) -> bool {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let newest = list.bounds_for_item(self.count() - 1);
        newest.is_some_and(|newest| newest.bottom() == list.viewport_bounds().bottom())
    }

    pub(super) fn below_the_foot(
        &self,
        index: usize,
    ) -> f32 {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let line = list.bounds_for_item(index).unwrap();
        f32::from(line.bottom() - list.viewport_bounds().bottom())
    }

    pub(super) fn above_the_head(
        &self,
        index: usize,
    ) -> f32 {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let line = list.bounds_for_item(index).unwrap();
        f32::from(list.viewport_bounds().top() - line.top())
    }

    pub(super) fn press_foot_of(
        &mut self,
        index: usize,
    ) {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let line = list.bounds_for_item(index).unwrap();
        let at = line.bottom_left() + point(px(300.0), px(-1.0));
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub(super) fn view_height(&self) -> f32 {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        f32::from(list.viewport_bounds().size.height)
    }

    pub(super) fn scroll_to(
        &mut self,
        index: usize,
    ) {
        self.dock.update(self.cx, |dock, cx| {
            dock.log.begin_at(index);
            dock.log.keep_place();
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    pub(super) fn press_foot_of_the_log(&mut self) {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let at = list.viewport_bounds().bottom_left() + point(px(300.0), px(-2.0));
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub(super) fn turn_the_wheel(
        &mut self,
        y: f32,
        by: f32,
    ) {
        self.cx.simulate_event(ScrollWheelEvent {
            position: point(px(300.0), px(y)),
            delta: ScrollDelta::Pixels(point(px(0.0), px(by))),
            modifiers: Modifiers::none(),
            touch_phase: TouchPhase::Moved,
        });
        self.cx.run_until_parked();
    }

    pub(super) fn press_line(
        &mut self,
        index: usize,
    ) {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let bounds = list.bounds_for_item(index).unwrap();
        let at = bounds.origin + point(px(300.0), px(8.0));
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }

    pub(super) fn drawn(&self) -> usize {
        let is_drawn = |index: &usize| self.height_of(*index).is_some();
        (0..self.count()).filter(is_drawn).count()
    }

    pub(super) fn page_moved_by(&self) -> f32 {
        let y = self
            .page
            .read_with(self.cx, |page, _| page.scroll.offset().y);
        f32::from(y)
    }

    pub(super) fn sequence(&self) -> Vec<u64> {
        let seq_of = |entry: &ConsoleEntry| match &entry.body {
            NewEntry::Log(record) => Some(record.seq),
            _ => None,
        };
        self.dock.read_with(self.cx, |dock, _| {
            let entries = &dock.controller.state.entries;
            entries.iter().filter_map(seq_of).collect()
        })
    }

    pub(super) async fn wait_for(
        &mut self,
        wanted: impl Fn(&ConsoleDock) -> bool,
    ) {
        wait_for(&self.dock, self.cx, wanted).await;
    }

    pub(super) async fn take_in(&mut self) {
        self.wait_for(|dock| dock.timers.contains_key(&TimerKind::Flush))
            .await;
        self.let_pass(FLUSH_MS);
    }

    pub(super) fn let_pass(
        &mut self,
        milliseconds: u64,
    ) {
        let executor = self.cx.executor();
        executor.advance_clock(Duration::from_millis(milliseconds));
        self.cx.run_until_parked();
    }
}

pub(super) async fn with_only(
    entries: Vec<NewEntry>,
    cx: &mut TestAppContext,
) -> Rig<'_> {
    let mut rig = Rig::new(cx).await;
    rig.open();
    rig.dock
        .update(rig.cx, |dock, _| dock.controller.state.clear());
    rig.says(entries);
    rig
}

pub(super) fn run_a_command(rig: &mut Rig) {
    rig.dock.update(rig.cx, |dock, cx| {
        let started = dock.controller.submit("list", 0).unwrap();
        let line = "list".into();
        assert_eq!(started, [ConsoleEffect::StartExec { run: 0, line }]);
        cx.notify();
    });
    rig.cx.run_until_parked();
}
