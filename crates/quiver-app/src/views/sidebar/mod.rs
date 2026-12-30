mod footer;
mod header;
mod hosts;
mod library;
mod menus;
mod modes;
mod parts;
mod search;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
mod tree;

use gpui::prelude::*;
use gpui::{
    div, App, Context, Div, Entity, MouseButton, MouseDownEvent, Render, Subscription, Task, Window,
};
use quiver_state::library::tree::LibraryTree;
use quiver_ui::{ActiveQuiver, KeepsPlace, MenuPlace};

use self::hosts::Hosts;
use self::library::Library;
use self::menus::MenuSubject;
use self::parts::drag::{end_listener, Drag};
use self::search::SearchField;
use self::tree::{FolderNaming, NamedRow};
use crate::bridge::{follow_store, observe_store};
use crate::model::AppModel;
use crate::views::menus::AsksForMenu;
use crate::window::WindowGrip;

pub(in crate::views) use self::hosts::icon_of;
pub use self::hosts::HostsRail;

const HEADER: &str = "sidebar.header";
const SEARCH: &str = "sidebar.searching";
const MODES: &str = "sidebar.modes";
const FOOTER: &str = "sidebar.footer";

pub struct Sidebar {
    pub(super) app: Entity<AppModel>,
    search: SearchField,
    library: Library,
    hosts: Hosts,
    naming: Option<FolderNaming>,
    named_row: Option<NamedRow>,
    menu_open_on: Option<MenuSubject>,
    reading_menu: Option<Task<()>>,
    grip: WindowGrip,
    drag: Drag,
    _following: Subscription,
}

impl Sidebar {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::read_library);
        follow_store(cx, services.library.store(), Self::read_library);
        let core_versions = app.read(cx).core_versions.clone();
        observe_store(cx, &core_versions);
        follow_store(cx, services.status.store(), Self::read_library);
        follow_store(cx, services.downloads.store(), Self::follow_jobs);
        observe_store(cx, services.host.store());
        observe_store(cx, services.connections.store());
        let crossing = app.read(cx).crossing.clone();
        follow_store(cx, &crossing, Self::follow_crossing);
        let library = crossing.read(|crossing| Library::of(crossing.shown(), app.read(cx)));
        let following = cx.observe_in(&app, window, |sidebar, _, window, cx| {
            sidebar.follow_app(window, cx);
        });
        Self {
            search: SearchField::new(&app, window, cx),
            app,
            library,
            hosts: Hosts::new(cx),
            naming: None,
            named_row: None,
            menu_open_on: None,
            reading_menu: None,
            grip: WindowGrip::default(),
            drag: Drag::new(window, cx),
            _following: following,
        }
    }

    pub fn has_menu_open(&self) -> bool {
        self.menu_open_on.is_some()
    }

    pub fn has_keyboard(
        &self,
        window: &Window,
    ) -> bool {
        self.has_menu_open() || self.hosts.has_keyboard(window)
    }

    fn edit_library(
        &self,
        change: impl FnOnce(&mut LibraryTree),
        cx: &App,
    ) {
        let library = &self.app.read(cx).services.library;
        library.edit_of(self.library.host(), change);
    }

    fn follow_app(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.follow_route(window, cx);
        self.library.follow_page(self.app.read(cx));
        if self.library.is_out_of_date(self.app.read(cx)) {
            self.read_library(cx);
        }
        cx.notify();
    }
}

impl Sidebar {
    fn tree_area(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let area = div().relative().flex_1().min_h_0();
        Self::takes_what_is_dropped(area, cx)
            .child(hosts::panes(self, window, cx))
            .child(hosts::wheel_listener(cx.entity()))
            .child(end_listener(cx.entity()))
    }
}

fn moving_the_window(
    area: Div,
    cx: &Context<Sidebar>,
) -> Div {
    area.on_mouse_down(
        MouseButton::Left,
        cx.listener(|sidebar, event, window, _| sidebar.grip.press(event, window)),
    )
    .on_mouse_move(cx.listener(|sidebar, event, window, _| sidebar.grip.travel(event, window)))
}

fn empty_place(
    area: Div,
    cx: &Context<Sidebar>,
) -> Div {
    let view = cx.entity();
    moving_the_window(area, cx).on_right_click(move |window, cx| {
        view.update(cx, |sidebar, cx| {
            sidebar.open_sidebar_menu(MenuPlace::AtPointer, window, cx);
        });
    })
}

impl Render for Sidebar {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.aim(window);
        let app = self.app.clone();
        self.hosts.follow_tabs(app.read(cx), cx);
        let ink = cx.quiver().palette.sidebar_foreground;
        let area = div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .text_color(ink)
            .capture_any_mouse_down(cx.listener(|sidebar, event: &MouseDownEvent, _, _| {
                sidebar.grip.let_go();
                sidebar.press(event);
            }));
        if self.is_resting(cx) {
            return self.at_first_launch(moving_the_window(area, cx), window, cx);
        }
        let header = header::header(self, window, cx).keeps_place(HEADER, window, cx);
        let search = search::search(self, cx).keeps_place(SEARCH, window, cx);
        let modes = modes::modes(self, window, cx).keeps_place(MODES, window, cx);
        let footer = footer::footer(self, window, cx).keeps_place(FOOTER, window, cx);
        empty_place(area, cx)
            .child(header)
            .child(search)
            .child(modes)
            .child(self.tree_area(window, cx))
            .child(footer)
    }
}
