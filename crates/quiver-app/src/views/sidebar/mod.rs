mod footer;
mod header;
mod library;
mod menus;
mod parts;
mod search;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod tree;

use gpui::prelude::*;
use gpui::{div, Context, Entity, MouseButton, Render, Subscription, Task, Window};
use quiver_ui::ActiveQuiver;

use self::library::Library;
use self::menus::MenuSubject;
use self::search::SearchField;
use self::tree::FolderNaming;
use crate::bridge::{follow_store, observe_store};
use crate::model::AppModel;
use crate::views::menus::AsksForMenu;
use crate::window::WindowGrip;

pub struct Sidebar {
    pub(super) app: Entity<AppModel>,
    search: SearchField,
    library: Library,
    naming: Option<FolderNaming>,
    menu_open_on: Option<MenuSubject>,
    reading_menu: Option<Task<()>>,
    grip: WindowGrip,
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
        let mut library = Library::default();
        library.read(app.read(cx));
        let following = cx.observe_in(&app, window, |sidebar, _, window, cx| {
            sidebar.follow_app(window, cx);
        });
        Self {
            search: SearchField::new(&app, window, cx),
            app,
            library,
            naming: None,
            menu_open_on: None,
            reading_menu: None,
            grip: WindowGrip::default(),
            _following: following,
        }
    }

    pub fn has_menu_open(&self) -> bool {
        self.menu_open_on.is_some()
    }

    fn follow_app(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.follow_route(window, cx);
        if self.library.is_out_of_date(self.app.read(cx)) {
            self.read_library(cx);
        }
        cx.notify();
    }
}

impl Render for Sidebar {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let ink = cx.quiver().palette.sidebar_foreground;
        let view = cx.entity();
        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .text_color(ink)
            .capture_any_mouse_down(cx.listener(|sidebar, _, _, _| sidebar.grip.let_go()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|sidebar, event, window, _| sidebar.grip.press(event, window)),
            )
            .on_mouse_move(
                cx.listener(|sidebar, event, window, _| sidebar.grip.travel(event, window)),
            )
            .on_menu(move |window, cx| {
                view.update(cx, |sidebar, cx| sidebar.open_sidebar_menu(window, cx));
            })
            .child(header::header(self, cx))
            .child(search::search(self, cx))
            .child(parts::tabs(self, cx))
            .child(tree::tree(self, window, cx))
            .child(footer::footer(self, cx))
    }
}
