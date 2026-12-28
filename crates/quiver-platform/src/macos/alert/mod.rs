mod open_sheet;

use std::cell::Cell;
use std::rc::Rc;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSModalResponse};
use objc2_foundation::NSString;

use super::tone::appearance_of;
use super::HostView;
use crate::{Notice, Question, Tone};

pub use open_sheet::OpenSheet;

const ESCAPE: &str = "\u{1b}";
const NO_KEY: &str = "";

pub fn ask_over(
    parent: &HostView,
    question: &Question,
    tone: Tone,
    answer: impl FnOnce(bool) + 'static,
) -> Option<OpenSheet> {
    show_over(parent, |main| alert_asking(question, main), tone, answer)
}

#[must_use]
pub fn tell_over(
    parent: &HostView,
    notice: &Notice,
    tone: Tone,
    answer: impl FnOnce(bool) + 'static,
) -> Option<OpenSheet> {
    show_over(parent, |main| alert_telling(notice, main), tone, answer)
}

fn show_over(
    parent: &HostView,
    alert: impl FnOnce(MainThreadMarker) -> Retained<NSAlert>,
    tone: Tone,
    answer: impl FnOnce(bool) + 'static,
) -> Option<OpenSheet> {
    let (window, main) = parent.window().zip(MainThreadMarker::new())?;
    let alert = alert(main);
    let open = OpenSheet {
        parent: window.clone(),
        sheet: alert.window(),
        is_open: Rc::new(Cell::new(true)),
    };
    objc2_app_kit::NSAppearanceCustomization::setAppearance(
        &*open.sheet,
        appearance_of(tone).as_deref(),
    );
    open.sheet.setPreventsApplicationTerminationWhenModal(false);
    let (answer, is_open) = (Cell::new(Some(answer)), Rc::clone(&open.is_open));
    let ended = RcBlock::new(move |response: NSModalResponse| {
        is_open.set(false);
        if let Some(answer) = answer.take() {
            answer(response == NSAlertFirstButtonReturn);
        }
    });
    alert.beginSheetModalForWindow_completionHandler(&window, Some(&ended));
    Some(open)
}

fn alert_asking(
    question: &Question,
    main: MainThreadMarker,
) -> Retained<NSAlert> {
    let alert = NSAlert::new(main);
    alert.setMessageText(&NSString::from_str(&question.title));
    alert.setInformativeText(&NSString::from_str(&question.message));
    alert.setAlertStyle(NSAlertStyle::Warning);
    let go = alert.addButtonWithTitle(&NSString::from_str(&question.go));
    if question.is_destructive {
        go.setHasDestructiveAction(true);
    }
    if !question.goes_ahead_on_return() {
        go.setKeyEquivalent(&NSString::from_str(NO_KEY));
    }
    let cancel = alert.addButtonWithTitle(&NSString::from_str(&question.cancel));
    cancel.setKeyEquivalent(&NSString::from_str(ESCAPE));
    alert
}

fn alert_telling(
    notice: &Notice,
    main: MainThreadMarker,
) -> Retained<NSAlert> {
    let alert = NSAlert::new(main);
    alert.setMessageText(&NSString::from_str(&notice.title));
    if let Some(message) = &notice.message {
        alert.setInformativeText(&NSString::from_str(message));
    }
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.addButtonWithTitle(&NSString::from_str(&notice.agree));
    alert
}
