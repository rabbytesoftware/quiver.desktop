use objc2::runtime::{AnyClass, Bool, Imp, Sel};
use objc2::{msg_send, sel};
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSView};

use super::host_view::HostView;
use super::method_swap::{swap_method, Swap};

type PerformKeyEquivalent = extern "C-unwind" fn(&NSView, Sel, &NSEvent) -> Bool;
type KeyDown = extern "C-unwind" fn(&NSView, Sel, &NSEvent);

pub(super) fn let_pages_have_keys(host: &HostView) {
    let class: &AnyClass = unsafe { msg_send![host.view(), class] };
    unsafe {
        swap_method(
            class,
            Swap {
                name: sel!(performKeyEquivalent:),
                kept_as: sel!(quiverPerformKeyEquivalent:),
                with: std::mem::transmute::<PerformKeyEquivalent, Imp>(perform_unless_page),
            },
        );
        swap_method(
            class,
            Swap {
                name: sel!(keyDown:),
                kept_as: sel!(quiverKeyDown:),
                with: std::mem::transmute::<KeyDown, Imp>(press_unless_page),
            },
        );
    }
}

pub(super) fn give_keys_back(host: &HostView) {
    if !page_has_keys(host.view()) {
        return;
    }
    if let Some(window) = host.window() {
        window.makeFirstResponder(Some(host.view()));
    }
}

fn page_has_keys(host: &NSView) -> bool {
    host.window()
        .and_then(|window| window.firstResponder())
        .and_then(|responder| responder.downcast::<NSView>().ok())
        .is_some_and(|view| !std::ptr::eq(&raw const *view, host) && view.isDescendantOf(host))
}

fn is_chord(flags: NSEventModifierFlags) -> bool {
    flags.intersects(NSEventModifierFlags::Command | NSEventModifierFlags::Control)
}

extern "C-unwind" fn perform_unless_page(
    host: &NSView,
    _selector: Sel,
    event: &NSEvent,
) -> Bool {
    if page_has_keys(host) {
        return Bool::NO;
    }
    unsafe { msg_send![host, quiverPerformKeyEquivalent: event] }
}

extern "C-unwind" fn press_unless_page(
    host: &NSView,
    _selector: Sel,
    event: &NSEvent,
) {
    if !page_has_keys(host) {
        let (): () = unsafe { msg_send![host, quiverKeyDown: event] };
        return;
    }
    if is_chord(event.modifierFlags()) {
        let _: Bool = unsafe { msg_send![host, quiverPerformKeyEquivalent: event] };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_command_and_control_make_a_chord() {
        const CASES: [(NSEventModifierFlags, bool); 5] = [
            (NSEventModifierFlags::Command, true),
            (NSEventModifierFlags::Control, true),
            (NSEventModifierFlags::Option, false),
            (NSEventModifierFlags::Shift, false),
            (NSEventModifierFlags(0), false),
        ];
        for (flags, wanted) in CASES {
            assert_eq!(is_chord(flags), wanted, "{flags:?}");
        }
        assert!(is_chord(
            NSEventModifierFlags::Command | NSEventModifierFlags::Shift
        ));
    }
}
