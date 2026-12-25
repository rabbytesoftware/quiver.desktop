use gtk::glib::prelude::Cast as _;
use gtk::prelude::{
    BoxExt as _, DialogExt as _, EntryExt as _, GtkWindowExt as _, MessageDialogExt as _,
};
use quiver_platform::page_dialogs::{PageDialog, PageDialogKind};

use crate::services::native_alert::{add_button, dialog_saying};

pub(super) struct ShownDialog {
    pub dialog: gtk::MessageDialog,
    typed: Option<gtk::EntryBuffer>,
}

impl ShownDialog {
    pub fn of(asked: &PageDialog) -> Self {
        let dialog = dialog_saying(&asked.headline, gtk::MessageType::Other);
        dialog.set_title(&asked.headline);
        dialog.set_secondary_text(Some(&asked.body));
        if asked.kind != PageDialogKind::Tell {
            add_button(&dialog, &asked.words.cancel, gtk::ResponseType::Cancel);
        }
        add_button(&dialog, &asked.words.agree, gtk::ResponseType::Accept);
        dialog.set_default_response(gtk::ResponseType::Accept);
        let typed = match &asked.kind {
            PageDialogKind::Ask { proposed } => add_field(&dialog, proposed),
            PageDialogKind::Tell | PageDialogKind::Confirm => None,
        };
        Self { dialog, typed }
    }

    pub fn answer_to(
        &self,
        response: gtk::ResponseType,
    ) -> Option<String> {
        if response != gtk::ResponseType::Accept {
            return None;
        }
        let typed = self.typed.as_ref().map(|typed| typed.text());
        Some(typed.unwrap_or_default())
    }
}

fn add_field(
    dialog: &gtk::MessageDialog,
    proposed: &str,
) -> Option<gtk::EntryBuffer> {
    let typed = gtk::EntryBuffer::new(Some(proposed));
    let field = gtk::Entry::with_buffer(&typed);
    field.set_activates_default(true);
    let words = dialog.message_area().downcast::<gtk::Box>();
    let words = words
        .inspect_err(|_| log::warn!("a question of an arrow's page has no room for its field"))
        .ok()?;
    words.pack_end(&field, false, false, 0);
    Some(typed)
}
