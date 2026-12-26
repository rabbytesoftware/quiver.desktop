use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use quiver_state::i18n::en::sidebar as keys;
use quiver_ui::{select_focused_text, InputEvent, InputState};

use super::super::Sidebar;
use super::NamedRow;

const RENAMING_CLICK: usize = 2;

pub(in crate::views::sidebar) struct FolderNaming {
    pub folder: String,
    pub input: Entity<InputState>,
    _events: Subscription,
}

fn heard(
    sidebar: &mut Sidebar,
    _: &Entity<InputState>,
    event: &InputEvent,
    window: &mut Window,
    cx: &mut Context<Sidebar>,
) {
    match event {
        InputEvent::Focus => select_focused_text(window, cx),
        InputEvent::PressEnter { .. } => sidebar.finish_naming_at_its_row(window, cx),
        InputEvent::Blur => sidebar.finish_naming(cx),
        InputEvent::Change => cx.notify(),
    }
}

impl Sidebar {
    pub(in crate::views::sidebar) fn new_folder(
        &self,
        cx: &Context<Self>,
    ) -> String {
        let app = self.app.read(cx);
        let (library, name) = (&app.services.library, app.t(keys::MENU_NEW_FOLDER));
        let id = library.store().read(|tree| tree.next_folder_id());
        self.edit_library(|tree| tree.add_folder(&id, &name), cx);
        id
    }

    pub(in crate::views::sidebar) fn add_folder(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.library.is_still {
            return;
        }
        let id = self.new_folder(cx);
        self.name_folder(&id, window, cx);
    }

    pub(in crate::views::sidebar) fn press_folder(
        &mut self,
        id: &str,
        times: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit_library(|tree| tree.toggle_folder(id), cx);
        if times == RENAMING_CLICK {
            self.name_folder(id, window, cx);
        }
    }

    pub(in crate::views::sidebar) fn name_folder(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.finish_naming(cx);
        let library = self.app.read(cx).services.library.clone();
        let name = library.store().read(|tree| {
            let folder = tree.folders().find(|folder| folder.id == id)?;
            Some(folder.name.clone())
        });
        let Some(name) = name else {
            return;
        };
        let input = cx.new(|cx| InputState::new(window, cx).default_value(name));
        input.update(cx, |input, cx| input.focus(window, cx));
        self.named_row = Some(NamedRow::of(id, cx));
        self.naming = Some(FolderNaming {
            folder: id.to_owned(),
            _events: cx.subscribe_in(&input, window, heard),
            input,
        });
        cx.notify();
    }

    pub(in crate::views::sidebar) fn finish_naming(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(naming) = self.naming.take() else {
            return;
        };
        let name = naming.input.read(cx).value();
        self.edit_library(|tree| tree.rename_folder(&naming.folder, &name), cx);
        cx.notify();
    }

    pub(in crate::views::sidebar) fn remove_folder(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        self.naming = None;
        self.edit_library(|tree| tree.remove_folder(id), cx);
        cx.notify();
    }
}
