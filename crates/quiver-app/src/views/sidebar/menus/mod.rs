mod commands;
mod menu_subject;
mod reading;
#[cfg(test)]
mod tests;

use gpui::{Context, Window};
use quiver_platform::platform_key;
use quiver_state::sidebar::{folder_menu, host_menu, sidebar_menu, ArrowRow, MenuLine};

use self::reading::read_detail;
use super::Sidebar;
use crate::views::menus;

pub(super) use self::menu_subject::MenuSubject;

impl Sidebar {
    pub(super) fn open_sidebar_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let lines = sidebar_menu(app.shell.sidebar_side, app.remote_control);
        self.show_menu(MenuSubject::Sidebar, &lines, window, cx);
    }

    pub(super) fn open_host_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_menu(MenuSubject::Host, &host_menu(), window, cx);
    }

    pub(super) fn open_folder_menu(
        &mut self,
        folder: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_menu(MenuSubject::Folder(folder), &folder_menu(), window, cx);
    }

    pub(super) fn open_arrow_menu(
        &mut self,
        row: ArrowRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let detail = read_detail(self.app.read(cx), &row.entry);
        self.reading_menu = Some(cx.spawn_in(window, async move |sidebar, cx| {
            let detail = detail.await;
            let shown = sidebar.update_in(cx, |sidebar, window, cx| {
                let library = &sidebar.app.read(cx).services.library;
                let lines = library
                    .store()
                    .read(|tree| row.menu(detail.as_ref(), &platform_key(), tree));
                let subject = MenuSubject::Arrow(row.entry.namespace);
                sidebar.show_menu(subject, &lines, window, cx);
            });
            if shown.is_err() {
                log::debug!("the window closed before the menu of its row opened");
            }
        }));
    }

    fn show_menu(
        &mut self,
        subject: MenuSubject,
        lines: &[MenuLine],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let translator = self.app.read(cx).translator;
        self.menu_open_on = Some(subject.clone());
        cx.notify();
        let view = cx.entity();
        let on_close = move |command, window: &mut Window, cx: &mut gpui::App| {
            view.update(cx, |sidebar, cx| {
                sidebar.menu_open_on = None;
                cx.notify();
                if let Some(command) = command {
                    sidebar.carry_out(&subject, command, window, cx);
                }
            });
        };
        menus::show(lines, &translator, on_close, window, cx);
    }
}
