use gpui::{
    point, px, Focusable, Modifiers, ScrollDelta, ScrollHandle, ScrollWheelEvent, TestAppContext,
    TouchPhase, VisualTestContext,
};
use http::Method;
use quiver_state::console::{ConsoleCommand, LogField, LogLevel, LogRecord, Note, Tone};
use quiver_state::console::{NewEntry, CONSOLE_FEATURE};
use quiver_state::core_api::FakeCoreApi;
use quiver_theme::Mode;
use serde_json::json;

use super::*;
use crate::demo::testing::demo_app;
use crate::shell::testing::tap;
use crate::views::starting::testing::core_app;
use crate::window::testing::{rooted, wear};

const LINES: u64 = 200;
const OVER_THE_LOG: f32 = 500.0;
const OVER_THE_PAGE: f32 = 100.0;
const LOGS: &str = "/v0/console/logs?level=debug";

struct Page {
    dock: Entity<ConsoleDock>,
    scroll: ScrollHandle,
}

impl Render for Page {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let page = div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(div().h(px(6000.0)));
        div().size_full().child(page).child(self.dock.clone())
    }
}

struct Rig<'a> {
    app: Entity<AppModel>,
    dock: Entity<ConsoleDock>,
    page: ScrollHandle,
    cx: &'a mut VisualTestContext,
}

impl<'a> Rig<'a> {
    fn new(cx: &'a mut TestAppContext) -> Self {
        let app = demo_app(cx);
        cx.update(|cx| wear(cx, Mode::Light));
        Self::of(app, cx)
    }

    fn of(
        app: Entity<AppModel>,
        cx: &'a mut TestAppContext,
    ) -> Self {
        cx.update(crate::menu::install);
        let (model, scroll) = (app.clone(), ScrollHandle::new());
        let page = scroll.clone();
        let (view, cx) = rooted(cx, move |window, cx| Page {
            dock: cx.new(|cx| ConsoleDock::new(model, window, cx)),
            scroll,
        });
        cx.simulate_resize(gpui::size(px(900.0), px(800.0)));
        cx.update(|window, _| window.activate_window());
        let dock = view.read_with(cx, |page, _| page.dock.clone());
        Self {
            app,
            dock,
            page,
            cx,
        }
    }

    fn open(&mut self) {
        self.app
            .update(self.cx, |model, cx| model.set_console_open(true, cx));
        self.cx.run_until_parked();
    }

    fn says(
        &mut self,
        entries: Vec<NewEntry>,
    ) {
        self.dock.update(self.cx, |dock, cx| {
            dock.controller.state.push(entries);
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    fn write(
        &mut self,
        text: &str,
    ) {
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    fn written(&self) -> String {
        self.dock
            .read_with(self.cx, |dock, cx| dock.input.read(cx).value().to_string())
    }

    fn has_keyboard(&mut self) -> bool {
        let input = self
            .dock
            .read_with(self.cx, |dock, cx| dock.input.read(cx).focus_handle(cx));
        self.cx.update(|window, _| input.is_focused(window))
    }

    fn newest(&self) -> NewEntry {
        self.dock.read_with(self.cx, |dock, _| {
            dock.controller.state.entries.last().unwrap().body.clone()
        })
    }

    fn count(&self) -> usize {
        self.dock
            .read_with(self.cx, |dock, _| dock.controller.state.entries.len())
    }

    fn height_of(
        &self,
        index: usize,
    ) -> Option<f32> {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        list.bounds_for_item(index)
            .map(|bounds| f32::from(bounds.size.height))
    }

    fn first_shown(&self) -> usize {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        list.logical_scroll_top().item_ix
    }

    fn is_at_newest(&self) -> bool {
        self.height_of(self.count() - 1).is_some()
    }

    fn turn_the_wheel(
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

    fn press_line(
        &mut self,
        index: usize,
    ) {
        let list = self.dock.read_with(self.cx, |dock, _| dock.log.state());
        let bounds = list.bounds_for_item(index).unwrap();
        let at = bounds.origin + point(px(300.0), px(8.0));
        self.cx.simulate_click(at, Modifiers::none());
        self.cx.run_until_parked();
    }
}

fn line(seq: u64) -> NewEntry {
    NewEntry::Log(LogRecord {
        seq,
        iso: "2026-10-11T09:30:01Z".into(),
        level: LogLevel::Info,
        component: "arrow".into(),
        msg: format!("line {seq}"),
        fields: vec![LogField {
            key: "took".into(),
            value: json!("3ms"),
        }],
    })
}

fn lines() -> Vec<NewEntry> {
    (0..LINES).map(line).collect()
}

#[gpui::test]
fn an_opened_console_has_the_keyboard_and_escape_closes_it(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    assert!(!rig.has_keyboard());
    rig.open();
    assert!(rig.has_keyboard());
    tap("escape", rig.cx);
    assert!(!rig.app.read_with(rig.cx, |model, _| model.console_open));
    assert!(!rig.has_keyboard());
}

#[gpui::test]
fn enter_runs_what_is_written_and_the_arrow_keys_bring_it_back(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    for command in ["clear", "help"] {
        rig.write(command);
        tap("enter", rig.cx);
        assert_eq!(rig.written(), "");
    }
    rig.dock.read_with(rig.cx, |dock, _| {
        let first = &dock.controller.state.entries[0].body;
        assert!(matches!(first, NewEntry::Cmd { text, .. } if text == "help"));
    });
    rig.write("li");
    for (key, wanted) in [
        ("up", "help"),
        ("up", "clear"),
        ("up", "clear"),
        ("down", "help"),
        ("down", "li"),
    ] {
        tap(key, rig.cx);
        assert_eq!(rig.written(), wanted, "{key}");
    }
}

#[gpui::test]
fn tab_completes_a_command_and_keeps_the_keyboard(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    let table = vec![ConsoleCommand {
        path: vec!["install".into()],
        short: String::new(),
        usage: String::new(),
    }];
    rig.dock.update(rig.cx, |dock, _| {
        dock.controller.state.set_commands(table);
    });
    for (typed, wanted) in [("ins", "install "), ("x", "install x")] {
        rig.write(typed);
        tap("tab", rig.cx);
        assert_eq!(rig.written(), wanted);
        assert!(rig.has_keyboard());
    }
}

#[gpui::test]
fn ctrl_c_ends_what_runs_and_says_nothing_when_nothing_does(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    let before = rig.count();
    tap("ctrl-c", rig.cx);
    assert_eq!(rig.count(), before);
    rig.dock.update(rig.cx, |dock, cx| {
        let started = dock.controller.submit("list", 0);
        assert!(!started.is_empty());
        cx.notify();
    });
    tap("ctrl-c", rig.cx);
    let cancelled = NewEntry::Note {
        tone: Tone::Info,
        note: Note::Cancelled,
    };
    assert_eq!(rig.newest(), cancelled);
    let running = |dock: &ConsoleDock| dock.controller.state.running;
    assert_eq!(rig.dock.read_with(rig.cx, |dock, _| running(dock)), 0);
}

#[gpui::test]
fn a_press_on_a_line_of_the_log_opens_it_and_another_closes_it(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    rig.says(lines());
    let (above, below) = (rig.count() - 9, rig.count() - 8);
    let closed = rig.height_of(above).unwrap();
    let first = rig.first_shown();
    rig.press_line(above);
    assert_eq!(rig.first_shown(), first);
    let open = rig.height_of(above).unwrap();
    assert!(open > 6.0 * closed, "{open} from {closed}");
    rig.press_line(above);
    assert_eq!(rig.height_of(above), Some(closed));
    rig.press_line(below);
    rig.press_line(above);
    assert_eq!(rig.height_of(above), Some(open));
    let still_open = rig
        .dock
        .read_with(rig.cx, |dock, _| dock.controller.state.expanded_id);
    let id = |dock: &ConsoleDock| dock.controller.state.entries[above].id;
    assert_eq!(
        still_open,
        Some(rig.dock.read_with(rig.cx, |dock, _| id(dock)))
    );
}

#[gpui::test]
fn the_log_stays_at_its_newest_line_until_someone_scrolls_away(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    rig.says(lines());
    assert!(rig.is_at_newest());
    rig.says(vec![line(LINES)]);
    assert!(rig.is_at_newest());

    rig.turn_the_wheel(OVER_THE_LOG, 200.0);
    let left_at = rig.first_shown();
    rig.says(lines());
    assert_eq!(rig.first_shown(), left_at);
    assert!(!rig.is_at_newest());

    rig.write("clear");
    tap("enter", rig.cx);
    rig.says(lines());
    assert!(rig.is_at_newest());

    rig.turn_the_wheel(OVER_THE_LOG, 200.0);
    rig.turn_the_wheel(OVER_THE_LOG, -200.0);
    rig.says(vec![line(LINES)]);
    assert!(rig.is_at_newest());
}

#[gpui::test]
fn the_wheel_over_the_console_leaves_the_page_where_it_is(cx: &mut TestAppContext) {
    let mut rig = Rig::new(cx);
    rig.open();
    rig.turn_the_wheel(OVER_THE_LOG, -120.0);
    assert_eq!(rig.page.offset().y, px(0.0));
    rig.turn_the_wheel(OVER_THE_PAGE, -120.0);
    assert_eq!(rig.page.offset().y, px(-120.0));
}

fn with_a_console(core: &FakeCoreApi) {
    let versions = json!({"version": "1", "features": [CONSOLE_FEATURE]});
    core.route(Method::GET, "/versions", versions);
    core.route(Method::GET, "/v0/console/commands", json!({"commands": []}));
}
