mod open_sheet;
mod question;

use std::cell::Cell;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSModalResponse};
use objc2_foundation::NSString;

use super::tone::appearance_of;
use super::HostView;
use crate::Tone;

pub use open_sheet::OpenSheet;
pub use question::Question;

const ESCAPE: &str = "\u{1b}";
const NO_KEY: &str = "";

pub fn ask_over(
    parent: &HostView,
    question: &Question,
    tone: Tone,
    answer: impl FnOnce(bool) + 'static,
) -> Option<OpenSheet> {
    let Some((window, main)) = parent.window().zip(MainThreadMarker::new()) else {
        return None;
    };
    let alert = alert_for(question, main);
    let sheet = alert.window();
    objc2_app_kit::NSAppearanceCustomization::setAppearance(
        &*sheet,
        appearance_of(tone).as_deref(),
    );
    sheet.setPreventsApplicationTerminationWhenModal(false);
    let answer = Cell::new(Some(answer));
    let ended = RcBlock::new(move |response: NSModalResponse| {
        if let Some(answer) = answer.take() {
            answer(response == NSAlertFirstButtonReturn);
        }
    });
    alert.beginSheetModalForWindow_completionHandler(&window, Some(&ended));
    Some(OpenSheet { window, sheet })
}

fn alert_for(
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
        go.setKeyEquivalent(&NSString::from_str(NO_KEY));
    }
    let cancel = alert.addButtonWithTitle(&NSString::from_str(&question.cancel));
    cancel.setKeyEquivalent(&NSString::from_str(ESCAPE));
    alert
}
