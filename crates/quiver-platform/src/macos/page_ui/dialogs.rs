use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::MainThreadOnly as _;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSModalResponse, NSTextField};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_web_kit::WKWebView;

use super::dialog_answer::DialogAnswer;
use super::dialog_pace::DialogPace;
use super::dialog_text::{body_of, headline_of};
use super::dialog_turn::DialogTurn;
use super::every_dialog::remember;
use super::open_dialog::OpenDialog;
use crate::PageSpeaker;

const ESCAPE: &str = "\u{1b}";
const FIELD: NSRect = NSRect::new(NSPoint::ZERO, NSSize::new(260.0, 24.0));

pub(in super::super) struct Dialogs {
    speaker: PageSpeaker,
    pace: RefCell<DialogPace>,
    open: RefCell<Option<OpenDialog>>,
    turn: Cell<DialogTurn>,
}

impl Dialogs {
    pub fn of(speaker: PageSpeaker) -> Rc<Self> {
        let dialogs = Rc::new(Self {
            speaker,
            pace: RefCell::default(),
            open: RefCell::default(),
            turn: Cell::default(),
        });
        remember(&dialogs);
        dialogs
    }

    pub fn tell(
        self: &Rc<Self>,
        view: &WKWebView,
        text: &NSString,
        done: impl FnOnce() + 'static,
    ) {
        self.show(self.telling(view, text), view, move |_| done());
    }

    pub fn confirm(
        self: &Rc<Self>,
        view: &WKWebView,
        text: &NSString,
        done: impl FnOnce(bool) + 'static,
    ) {
        self.show(self.asking(view, text), view, done);
    }

    pub fn ask(
        self: &Rc<Self>,
        view: &WKWebView,
        text: &NSString,
        proposed: Option<&NSString>,
        done: impl FnOnce(Option<Retained<NSString>>) + 'static,
    ) {
        let alert = self.asking(view, text);
        let field = NSTextField::initWithFrame(NSTextField::alloc(view.mtm()), FIELD);
        if let Some(proposed) = proposed {
            field.setStringValue(proposed);
        }
        alert.setAccessoryView(Some(&field));
        alert.layout();
        alert.window().setInitialFirstResponder(Some(&field));
        self.show(alert, view, move |agreed| {
            done(agreed.then(|| field.stringValue()));
        });
    }

    pub fn may_ask(&self) -> bool {
        self.turn.get().is_free()
    }

    pub fn end(&self) {
        self.turn.set(DialogTurn::Over);
        drop(self.open.take());
    }

    fn telling(
        &self,
        view: &WKWebView,
        text: &NSString,
    ) -> Retained<NSAlert> {
        let alert = NSAlert::new(view.mtm());
        alert.setMessageText(&NSString::from_str(&headline_of(&self.speaker.name)));
        alert.setInformativeText(&NSString::from_str(&body_of(&text.to_string())));
        alert.addButtonWithTitle(&NSString::from_str(&self.speaker.words.agree));
        alert
    }

    fn asking(
        &self,
        view: &WKWebView,
        text: &NSString,
    ) -> Retained<NSAlert> {
        let alert = self.telling(view, text);
        let cancel = alert.addButtonWithTitle(&NSString::from_str(&self.speaker.words.cancel));
        cancel.setKeyEquivalent(&NSString::from_str(ESCAPE));
        alert
    }

    fn show(
        self: &Rc<Self>,
        alert: Retained<NSAlert>,
        view: &WKWebView,
        answered: impl FnOnce(bool) + 'static,
    ) {
        let answer = Rc::new(DialogAnswer::to(answered));
        let Some(parent) = view.window() else {
            return;
        };
        if !self.may_ask() || !self.pace.borrow_mut().allows(Instant::now()) {
            return;
        }
        let sheet = alert.window();
        sheet.setPreventsApplicationTerminationWhenModal(false);
        let open = OpenDialog {
            sheet,
            parent: parent.clone(),
            answer: answer.clone(),
        };
        self.open.replace(Some(open));
        self.turn.set(DialogTurn::Taken);
        let dialogs = Rc::downgrade(self);
        let ended = RcBlock::new(move |response: NSModalResponse| {
            answer.give(response == NSAlertFirstButtonReturn);
            if let Some(dialogs) = dialogs.upgrade() {
                dialogs.pace.borrow_mut().answered(Instant::now());
                drop(dialogs.open.take());
                dialogs.turn.set(dialogs.turn.get().given_back());
            }
        });
        alert.beginSheetModalForWindow_completionHandler(&parent, Some(&ended));
    }
}
