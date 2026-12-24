use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{App, Modifiers, MouseButton, VisualTestContext, Window};
use quiver_ui::{install_menu, MenuLine, MenuPlace, PickFn, SystemMenu};
use tokio::sync::Notify;

use crate::demo::testing::TestWaker;

type OpenMenu = (Vec<MenuLine>, PickFn);

#[derive(Clone, Default)]
pub(crate) struct MenuInHand {
    open: Rc<RefCell<Option<OpenMenu>>>,
    opened: Rc<Notify>,
    place: Rc<Cell<MenuPlace>>,
    waker: TestWaker,
}

impl SystemMenu for MenuInHand {
    fn open(
        &self,
        place: MenuPlace,
        lines: Vec<MenuLine>,
        on_close: PickFn,
        _: &mut Window,
        _: &mut App,
    ) {
        self.place.set(place);
        self.open.replace(Some((lines, on_close)));
        self.opened.notify_one();
    }
}

fn label(line: &MenuLine) -> Option<&str> {
    match line {
        MenuLine::Heading(label)
        | MenuLine::Item(label)
        | MenuLine::Checked(label)
        | MenuLine::Submenu(label, _) => Some(label),
        MenuLine::Separator => None,
    }
}

impl MenuInHand {
    pub(crate) fn install(cx: &mut App) -> Self {
        let menu = Self {
            waker: cx.global::<TestWaker>().clone(),
            ..Self::default()
        };
        install_menu(cx, menu.clone());
        menu
    }

    pub(crate) async fn opened(&self) {
        self.waker.learn().await;
        while self.open.borrow().is_none() {
            self.opened.notified().await;
        }
    }

    pub(crate) fn place(&self) -> MenuPlace {
        self.place.get()
    }

    pub(crate) fn labels(&self) -> Vec<String> {
        let open = self.open.borrow();
        let Some((lines, _)) = open.as_ref() else {
            return Vec::new();
        };
        MenuLine::read_down(lines)
            .into_iter()
            .filter_map(label)
            .map(str::to_owned)
            .collect()
    }

    pub(crate) fn pick(
        &self,
        wanted: &str,
        cx: &mut VisualTestContext,
    ) {
        let (lines, close) = self.open.take().unwrap();
        let at = MenuLine::read_down(&lines)
            .into_iter()
            .position(|line| label(line) == Some(wanted));
        cx.update(|window, cx| close(Some(at.expect(wanted)), window, cx));
        cx.run_until_parked();
    }
}

pub(crate) fn right_click(
    selector: &'static str,
    cx: &mut VisualTestContext,
) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
}
