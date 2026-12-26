use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSApplicationTerminateReply};
use objc2_quartz_core::CATransaction;

use super::page_ui::end_every_dialog;

type ShouldTerminate =
    extern "C-unwind" fn(&AnyObject, Sel, *const NSApplication) -> NSApplicationTerminateReply;

#[must_use]
pub fn end_dialogs_before_quitting() -> bool {
    let delegate =
        MainThreadMarker::new().and_then(|main| NSApplication::sharedApplication(main).delegate());
    let Some(delegate) = delegate else {
        return false;
    };
    let delegate: &AnyObject = (*delegate).as_ref();
    ask_first(delegate.class())
}

fn ask_first(class: &AnyClass) -> bool {
    let class = std::ptr::from_ref(class).cast_mut();
    let added = unsafe {
        class_addMethod(
            class,
            sel!(applicationShouldTerminate:),
            std::mem::transmute::<ShouldTerminate, Imp>(should_terminate),
            c"Q@:@".as_ptr(),
        )
    };
    added.as_bool()
}

extern "C-unwind" fn should_terminate(
    _delegate: &AnyObject,
    _selector: Sel,
    app: *const NSApplication,
) -> NSApplicationTerminateReply {
    end_every_dialog();
    if let Some(app) = unsafe { app.as_ref() } {
        take_the_windows_off_the_screen(app);
    }
    NSApplicationTerminateReply::TerminateNow
}

fn take_the_windows_off_the_screen(app: &NSApplication) {
    app.windows()
        .iter()
        .for_each(|window| window.orderOut(None));
    CATransaction::flush();
}

#[cfg(test)]
mod tests {
    use objc2::rc::Retained;
    use objc2::{define_class, msg_send, AllocAnyThread as _, ClassType as _};
    use objc2_foundation::NSObject;

    use super::*;
    use crate::macos::page_ui::Dialogs;
    use crate::PageSpeaker;

    define_class!(
        #[unsafe(super(NSObject))]
        #[name = "QuiverTestDelegate"]
        struct Delegate;
    );

    #[test]
    fn whoever_ends_quiver_the_dialogs_end_first_and_nothing_stops_it() {
        let page = Dialogs::of(PageSpeaker::default());
        assert!(ask_first(Delegate::class()));

        let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(), init] };
        let nobody: *const NSApplication = std::ptr::null();
        let reply: NSApplicationTerminateReply =
            unsafe { msg_send![&*delegate, applicationShouldTerminate: nobody] };

        assert_eq!(reply, NSApplicationTerminateReply::TerminateNow);
        assert!(!page.may_ask());
        assert!(!ask_first(Delegate::class()));
    }
}
