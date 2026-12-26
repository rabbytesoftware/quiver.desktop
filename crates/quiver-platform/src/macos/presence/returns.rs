use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationDidChangeOcclusionStateNotification, NSApplicationOcclusionState,
    NSWorkspace, NSWorkspaceDidWakeNotification,
};
use objc2_foundation::NSNotificationCenter;

use crate::macos::observer::Observer;
use crate::presence::{comes_back, Comeback};

#[derive(Debug)]
pub struct Returns {
    _heard: [Observer; 2],
}

impl Returns {
    pub(super) fn told_to(
        is_hidden: Arc<AtomicBool>,
        tell: impl Fn(Comeback) + Send + Sync + 'static,
    ) -> Self {
        let tell = Arc::new(tell);
        let tell_awake = Arc::clone(&tell);
        let woke = Observer::of(
            unsafe { NSWorkspaceDidWakeNotification },
            NSWorkspace::sharedWorkspace().notificationCenter(),
            move || tell_awake(Comeback::Awake),
        );
        let shown = Observer::of(
            unsafe { NSApplicationDidChangeOcclusionStateNotification },
            NSNotificationCenter::defaultCenter(),
            move || {
                if app_is_seen().is_some_and(|is_seen| comes_back(&is_hidden, is_seen)) {
                    tell(Comeback::InSight);
                }
            },
        );
        Self {
            _heard: [woke, shown],
        }
    }
}

fn app_is_seen() -> Option<bool> {
    let app = NSApplication::sharedApplication(MainThreadMarker::new()?);
    let state = app.occlusionState();
    Some(state.contains(NSApplicationOcclusionState::Visible))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn the_computer_wakes() {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        unsafe { center.postNotificationName_object(NSWorkspaceDidWakeNotification, None) };
    }

    #[test]
    fn a_computer_that_wakes_is_told_as_long_as_somebody_listens() {
        let told = Arc::<Mutex<Vec<Comeback>>>::default();
        let telling = Arc::clone(&told);
        let returns = Returns::told_to(Arc::default(), move |comeback| {
            telling.lock().unwrap().push(comeback);
        });
        the_computer_wakes();
        drop(returns);
        the_computer_wakes();
        assert_eq!(*told.lock().unwrap(), [Comeback::Awake]);
    }
}
