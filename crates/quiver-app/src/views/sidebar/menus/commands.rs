use gpui::{Context, Window};
use quiver_state::library::placement::{Dragged, Landing};
use quiver_state::settings::SettingsTab;
use quiver_state::sidebar::MenuCommand;

use super::MenuSubject;
use crate::model::Route;
use crate::views::remote::open_adding;
use crate::views::sidebar::Sidebar;

impl Sidebar {
    pub(super) fn carry_out(
        &mut self,
        host: &str,
        subject: &MenuSubject,
        command: MenuCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match command {
            MenuCommand::HideSidebar => self.app.update(cx, |app, cx| app.hide_sidebar(cx)),
            MenuCommand::PutSidebarOn(side) => {
                self.app.update(cx, |app, cx| app.put_sidebar_on(side, cx));
            }
            MenuCommand::Settings => self.open_settings(SettingsTab::General, cx),
            MenuCommand::ManageHosts => self.open_settings(SettingsTab::Remote, cx),
            MenuCommand::AddHost => open_adding(&self.app, window, cx),
            command if self.library.host() == host => {
                self.carry_out_in_library(subject, command, window, cx);
            }
            _ => log::warn!("the menu belongs to {host}, which is no longer shown"),
        }
    }

    fn carry_out_in_library(
        &mut self,
        subject: &MenuSubject,
        command: MenuCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (subject, command) {
            (_, MenuCommand::NewFolder) => self.add_folder(window, cx),
            (MenuSubject::Folder(id), MenuCommand::RenameFolder) => {
                self.name_folder(id, window, cx);
            }
            (MenuSubject::Folder(id), MenuCommand::RemoveFolder) => self.remove_folder(id, cx),
            (MenuSubject::Arrow(arrow), command) => {
                self.carry_out_on_arrow(arrow, command, window, cx);
            }
            (subject, command) => log::warn!("{subject:?} has no {command:?} in its menu"),
        }
    }

    fn carry_out_on_arrow(
        &mut self,
        arrow: &str,
        command: MenuCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match command {
            MenuCommand::MoveToTopLevel => self.move_arrow(arrow, &Landing::End, cx),
            MenuCommand::MoveToFolder(id) => self.move_arrow(arrow, &Landing::Into(id), cx),
            MenuCommand::MoveToNewFolder => {
                let id = self.new_folder(cx);
                self.move_arrow(arrow, &Landing::Into(id.clone()), cx);
                self.name_folder(&id, window, cx);
            }
            MenuCommand::ArrowSettings | MenuCommand::Inspect => {
                let page = Route::arrow(arrow);
                self.app.update(cx, |app, cx| app.navigate(page, cx));
            }
            command => log::warn!("an arrow has no {command:?} in its menu"),
        }
    }

    fn move_arrow(
        &self,
        arrow: &str,
        landing: &Landing,
        cx: &Context<Self>,
    ) {
        let arrow = Dragged::Arrow(arrow.to_owned());
        self.edit_library(|tree| tree.drop_at(&arrow, landing), cx);
    }

    fn open_settings(
        &self,
        tab: SettingsTab,
        cx: &mut Context<Self>,
    ) {
        let page = Route::Settings { tab };
        self.app.update(cx, |app, cx| app.navigate(page, cx));
    }
}
