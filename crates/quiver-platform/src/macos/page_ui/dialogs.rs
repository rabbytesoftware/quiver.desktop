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
use super::open_dialog::OpenDialog;

const AGREE: &str = "OK";
const CANCEL: &str = "Cancel";
const FIELD: NSRect = NSRect::new(NSPoint::ZERO, NSSize::new(260.0, 24.0));

#[derive(Default)]
pub(super) struct Dialogs {
    pace: RefCell<DialogPace>,
    open: RefCell<Option<OpenDialog>>,
    are_over: Cell<bool>,
}

impl Dialogs {
    pub fn tell(
        self: &Rc<Self>,
        view: &WKWebView,
        text: &NSString,
        done: impl FnOnce() + 'static,
    ) {
        self.show(telling(view, text), view, move |_| done());
    }

    pub fn confirm(
        self: &Rc<Self>,
        view: &WKWebView,
        text: &NSString,
        done: impl FnOnce(bool) + 'static,
    ) {
        self.show(asking(view, text), view, done);
    }

    pub fn ask(
        self: &Rc<Self>,
        view: &WKWebView,
        text: &NSString,
        proposed: Option<&NSString>,
        done: impl FnOnce(Option<Retained<NSString>>) + 'static,
    ) {
        let alert = asking(view, text);
        let field = NSTextField::initWithFrame(NSTextField::alloc(view.mtm()), FIELD);
        if let Some(proposed) = proposed {
            field.setStringValue(proposed);
        }
        alert.setAccessoryView(Some(&field));
        self.show(alert, view, move |agreed| {
            done(agreed.then(|| field.stringValue()));
        });
    }

    pub fn end(&self) {
        self.are_over.set(true);
        drop(self.open.take());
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
        let is_busy = self.are_over.get() || self.open.borrow().is_some();
        if is_busy || !self.pace.borrow_mut().allows(Instant::now()) {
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
        let dialogs = Rc::downgrade(self);
        let ended = RcBlock::new(move |response: NSModalResponse| {
            answer.give(response == NSAlertFirstButtonReturn);
            if let Some(dialogs) = dialogs.upgrade() {
                dialogs.pace.borrow_mut().answered(Instant::now());
                drop(dialogs.open.take());
            }
        });
        alert.beginSheetModalForWindow_completionHandler(&parent, Some(&ended));
    }
}

fn telling(
    view: &WKWebView,
    text: &NSString,
) -> Retained<NSAlert> {
    let alert = NSAlert::new(view.mtm());
    alert.setMessageText(text);
    alert.addButtonWithTitle(&NSString::from_str(AGREE));
    alert
}

fn asking(
    view: &WKWebView,
    text: &NSString,
) -> Retained<NSAlert> {
    let alert = telling(view, text);
    alert.addButtonWithTitle(&NSString::from_str(CANCEL));
    alert
}
