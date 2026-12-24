use gpui::{Context, Window};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::library::placement::{Dragged, Landing};
use quiver_state::namespace::bare_namespace;
use quiver_state::settings::SettingsTab;
use quiver_state::sidebar::MenuCommand;

use super::MenuSubject;
use crate::model::Route;
use crate::views::sidebar::Sidebar;
use crate::views::starting;

impl Sidebar {
    pub(super) fn carry_out(
        &mut self,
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
            MenuCommand::ManageHosts | MenuCommand::AddHost => {
                self.open_settings(SettingsTab::Remote, cx);
            }
            MenuCommand::NewFolder => self.add_folder(window, cx),
            command => self.carry_out_on(subject, command, window, cx),
        }
    }

    fn carry_out_on(
        &mut self,
        subject: &MenuSubject,
        command: MenuCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (subject, command) {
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
            MenuCommand::Run(kind) => starting::run(&self.app, arrow, kind, cx),
            MenuCommand::RunMethod(name) => {
                let host = self.app.read(cx).services.host.id();
                let request = StartRequest::new(&host, arrow, Action::Run(name));
                starting::start(&self.app, request, cx);
            }
            MenuCommand::OpenWindow => {
                self.app
                    .update(cx, |app, cx| app.open_own_window(arrow, cx));
            }
            MenuCommand::MoveToTopLevel => self.move_arrow(arrow, &Landing::End, cx),
            MenuCommand::MoveToFolder(id) => self.move_arrow(arrow, &Landing::Into(id), cx),
            MenuCommand::MoveToNewFolder => {
                let id = self.new_folder(cx);
                self.move_arrow(arrow, &Landing::Into(id.clone()), cx);
                self.name_folder(&id, window, cx);
            }
            MenuCommand::OpenPage | MenuCommand::ArrowSettings | MenuCommand::Inspect => {
                let page = Route::arrow(bare_namespace(arrow));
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
        let library = &self.app.read(cx).services.library;
        library.edit(|tree| tree.drop_at(&Dragged::Arrow(arrow.to_owned()), landing));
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
