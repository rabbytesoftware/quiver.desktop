mod open_dialog;
mod shown_dialog;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gtk::glib;
use quiver_platform::page_dialogs::{DialogAnswer, DialogTurns, PageDialog, PageDialogKind};
use quiver_platform::PageSpeaker;
use tokio::sync::oneshot;
use webkit2gtk::{ScriptDialog, ScriptDialogType, WebView, WebViewExt as _};

use crate::services::native_alert::show_over;
use open_dialog::OpenDialog;
use shown_dialog::ShownDialog;

pub(super) struct Dialogs {
    speaker: PageSpeaker,
    parent: Option<u32>,
    turns: DialogTurns,
    open: RefCell<Option<OpenDialog>>,
}

impl Dialogs {
    pub fn on(
        view: &WebView,
        parent: Option<u32>,
        speaker: PageSpeaker,
    ) -> Rc<Self> {
        let dialogs = Rc::new(Self {
            speaker,
            parent,
            turns: DialogTurns::default(),
            open: RefCell::default(),
        });
        let asked = Rc::downgrade(&dialogs);
        view.connect_script_dialog(move |_, dialog| {
            if let Some(dialogs) = asked.upgrade() {
                dialogs.hear(dialog);
            }
            true
        });
        dialogs
    }

    pub fn end(&self) {
        self.turns.end();
        drop(self.open.take());
    }

    fn hear(
        self: &Rc<Self>,
        asked: &ScriptDialog,
    ) {
        let kind = match asked.dialog_type() {
            ScriptDialogType::BeforeUnloadConfirm => return asked.confirm_set_confirmed(true),
            ScriptDialogType::Confirm => PageDialogKind::Confirm,
            ScriptDialogType::Prompt => PageDialogKind::Ask {
                proposed: asked
                    .prompt_get_default_text()
                    .map(Into::into)
                    .unwrap_or_default(),
            },
            _ => PageDialogKind::Tell,
        };
        self.turns.hear_a_question(Instant::now());
        if !self.turns.may_ask() {
            return;
        }
        self.turns.take();
        let text = asked.message().unwrap_or_default();
        let asked = asked.clone();
        let answer = DialogAnswer::to(move |given| tell(given, &asked));
        let shown = ShownDialog::of(&PageDialog::of(&self.speaker, kind, &text));
        self.show(shown, answer);
    }

    fn show(
        self: &Rc<Self>,
        shown: ShownDialog,
        answer: DialogAnswer<Option<String>>,
    ) {
        let (reply, response) = oneshot::channel();
        let dialog = shown.dialog.clone();
        self.open.replace(Some(OpenDialog { dialog, answer }));
        show_over(&shown.dialog, self.parent, reply);
        let dialogs = Rc::downgrade(self);
        glib::MainContext::default().spawn_local(async move {
            let given = response.await.ok();
            if let Some(dialogs) = dialogs.upgrade() {
                dialogs.answered(given.and_then(|given| shown.answer_to(given)));
            }
        });
    }

    fn answered(
        &self,
        given: Option<String>,
    ) {
        let Some(open) = self.open.take() else {
            return;
        };
        self.turns.give_back(Instant::now());
        open.answer.give(given);
    }
}

fn tell(
    given: Option<String>,
    asked: &ScriptDialog,
) {
    match (asked.dialog_type(), given) {
        (ScriptDialogType::Confirm, Some(_)) => asked.confirm_set_confirmed(true),
        (ScriptDialogType::Prompt, Some(typed)) => asked.prompt_set_text(&typed),
        _ => {}
    }
    asked.close();
}

#[cfg(test)]
mod tests;
