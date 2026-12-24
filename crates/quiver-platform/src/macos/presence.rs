use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationDidChangeOcclusionStateNotification, NSApplicationOcclusionState,
    NSWorkspace, NSWorkspaceDidWakeNotification,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSNotificationName};

use crate::Result;

static IS_SEEN: AtomicBool = AtomicBool::new(true);

pub(crate) fn is_seen() -> bool {
    IS_SEEN.load(Ordering::Relaxed)
}

pub(crate) fn on_return(tell: impl Fn() + Send + Sync + 'static) -> Result<()> {
    let tell = Arc::new(tell);
    let has_woken = Arc::clone(&tell);
    hear(
        &NSWorkspace::sharedWorkspace().notificationCenter(),
        unsafe { NSWorkspaceDidWakeNotification },
        move || has_woken(),
    );
    hear(
        &NSNotificationCenter::defaultCenter(),
        unsafe { NSApplicationDidChangeOcclusionStateNotification },
        move || {
            if app_is_seen().is_some_and(has_come_back) {
                tell();
            }
        },
    );
    Ok(())
}

fn hear(
    center: &NSNotificationCenter,
    name: &NSNotificationName,
    act: impl Fn() + Send + Sync + 'static,
) {
    let act = RcBlock::new(move |_: NonNull<NSNotification>| act());
    let _kept_by_the_center =
        unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &act) };
}

fn app_is_seen() -> Option<bool> {
    let app = NSApplication::sharedApplication(MainThreadMarker::new()?);
    let state = app.occlusionState();
    Some(state.contains(NSApplicationOcclusionState::Visible))
}

fn has_come_back(is_seen: bool) -> bool {
    !IS_SEEN.swap(is_seen, Ordering::Relaxed) && is_seen
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;

    use super::*;

    #[test]
    fn a_computer_that_wakes_is_told() {
        let told = Arc::new(AtomicUsize::new(0));
        let telling = Arc::clone(&told);
        on_return(move || {
            telling.fetch_add(1, Ordering::Relaxed);
        })
        .unwrap();
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        unsafe {
            center.postNotificationName_object(NSWorkspaceDidWakeNotification, None);
        }
        assert_eq!(told.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn only_an_app_that_was_out_of_sight_comes_back() {
        let came_back = [true, false, false, true, true].map(has_come_back);
        assert_eq!(came_back, [false, false, false, true, false]);
        assert!(is_seen());
    }
}
