mod commands;
mod menu_subject;
#[cfg(test)]
mod tests;

use gpui::{App, Context, Window};
use quiver_state::sidebar::{
    folder_menu, host_menu, sidebar_menu, ArrowNow, ArrowRow, MenuCommand, MenuLine,
};
use quiver_ui::MenuPlace;

use super::Sidebar;
use crate::model::AppModel;
use crate::views::menus::{self, ArrowAsked};

pub(super) use self::menu_subject::MenuSubject;

impl Sidebar {
    pub(super) fn open_sidebar_menu(
        &mut self,
        place: MenuPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let lines = sidebar_menu(
            app.shell.sidebar_side,
            app.remote_control,
            self.library.state(),
        );
        self.show_menu(MenuSubject::Sidebar, place, &lines, window, cx);
    }

    pub(super) fn open_host_menu(
        &mut self,
        place: MenuPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_menu(MenuSubject::Host, place, &host_menu(), window, cx);
    }

    pub(super) fn open_folder_menu(
        &mut self,
        folder: String,
        place: MenuPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_menu(
            MenuSubject::Folder(folder),
            place,
            &folder_menu(),
            window,
            cx,
        );
    }

    pub(super) fn open_arrow_menu(
        &mut self,
        row: ArrowRow,
        place: MenuPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let arrow = row.entry.namespace.clone();
        let asked = ArrowAsked::new(&self.app, self.library.host(), &arrow).at(place);
        let on_close = self.begin_menu(MenuSubject::Arrow(arrow), cx);
        let lines = move |now: &ArrowNow<'_>, app: &AppModel| {
            let library = app.services.library.store();
            library.read(|tree| row.menu(now, tree))
        };
        self.reading_menu = Some(asked.read_and_show(lines, on_close, window, cx));
    }

    fn show_menu(
        &mut self,
        subject: MenuSubject,
        place: MenuPlace,
        lines: &[MenuLine],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let translator = self.app.read(cx).translator;
        let on_close = self.begin_menu(subject, cx);
        menus::show(place, lines, &translator, on_close, window, cx);
    }

    fn begin_menu(
        &mut self,
        subject: MenuSubject,
        cx: &mut Context<Self>,
    ) -> impl FnOnce(Option<MenuCommand>, &mut Window, &mut App) + 'static {
        self.reading_menu = None;
        self.menu_open_on = Some(subject.clone());
        cx.notify();
        let (view, host) = (cx.entity(), self.library.host().to_owned());
        move |command, window, cx| {
            view.update(cx, |sidebar, cx| {
                sidebar.unmark(&subject, cx);
                if let Some(command) = command {
                    sidebar.carry_out(&host, &subject, command, window, cx);
                }
            });
        }
    }

    fn unmark(
        &mut self,
        subject: &MenuSubject,
        cx: &mut Context<Self>,
    ) {
        if self.menu_open_on.as_ref() == Some(subject) {
            self.menu_open_on = None;
            cx.notify();
        }
    }
}
