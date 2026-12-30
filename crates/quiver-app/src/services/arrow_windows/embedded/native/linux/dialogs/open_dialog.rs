use gtk::prelude::DialogExt as _;
use quiver_platform::page_dialogs::DialogAnswer;

pub(super) struct OpenDialog {
    pub dialog: gtk::MessageDialog,
    pub answer: DialogAnswer<Option<String>>,
}

impl Drop for OpenDialog {
    fn drop(&mut self) {
        self.answer.give(None);
        self.dialog.response(gtk::ResponseType::None);
    }
}
