use block2::RcBlock;
use objc2::rc::Retained;
use objc2::MainThreadOnly as _;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSModalResponse, NSTextField};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_web_kit::WKWebView;

use super::dialog_answer::DialogAnswer;

const AGREE: &str = "OK";
const CANCEL: &str = "Cancel";
const FIELD: NSRect = NSRect::new(NSPoint::ZERO, NSSize::new(260.0, 24.0));

pub(super) fn tell(
    view: &WKWebView,
    message: &NSString,
    done: impl FnOnce() + 'static,
) {
    let alert = dialog(view, message, &[AGREE]);
    show(alert, view, move |_| done());
}

pub(super) fn confirm(
    view: &WKWebView,
    message: &NSString,
    done: impl FnOnce(bool) + 'static,
) {
    show(dialog(view, message, &[AGREE, CANCEL]), view, done);
}

pub(super) fn ask(
    view: &WKWebView,
    message: &NSString,
    text: Option<&NSString>,
    done: impl FnOnce(Option<Retained<NSString>>) + 'static,
) {
    let alert = dialog(view, message, &[AGREE, CANCEL]);
    let field = NSTextField::initWithFrame(NSTextField::alloc(view.mtm()), FIELD);
    if let Some(text) = text {
        field.setStringValue(text);
    }
    alert.setAccessoryView(Some(&field));
    show(alert, view, move |agreed| {
        done(agreed.then(|| field.stringValue()));
    });
}

fn dialog(
    view: &WKWebView,
    message: &NSString,
    buttons: &[&str],
) -> Retained<NSAlert> {
    let alert = NSAlert::new(view.mtm());
    alert.setMessageText(message);
    for title in buttons {
        alert.addButtonWithTitle(&NSString::from_str(title));
    }
    alert
}

fn show(
    alert: Retained<NSAlert>,
    view: &WKWebView,
    answered: impl FnOnce(bool) + 'static,
) {
    let answer = DialogAnswer::to(answered);
    let Some(window) = view.window() else {
        return;
    };
    let ended = RcBlock::new(move |response: NSModalResponse| {
        answer.give(response == NSAlertFirstButtonReturn);
    });
    alert.beginSheetModalForWindow_completionHandler(&window, Some(&ended));
}
