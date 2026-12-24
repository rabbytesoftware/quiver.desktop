use objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification};

use crate::macos::observer::Observer;
use crate::motion::MotionPreference;
use crate::Result;

#[derive(Debug)]
pub struct MotionWatch {
    _heard: Observer,
}

impl MotionWatch {
    pub fn told_to(tell: impl Fn(MotionPreference) + Send + Sync + 'static) -> Result<Self> {
        tell(current());
        let heard = Observer::of(
            unsafe { NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification },
            NSWorkspace::sharedWorkspace().notificationCenter(),
            move || tell(current()),
        );
        Ok(Self { _heard: heard })
    }
}

fn current() -> MotionPreference {
    let is_reduced = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
    MotionPreference::animated(!is_reduced)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    fn the_options_change() {
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let name = unsafe { NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification };
        unsafe { center.postNotificationName_object(name, None) };
    }

    #[test]
    fn the_setting_is_told_at_once_and_at_each_change_as_long_as_somebody_listens() {
        let (told, tells) = channel();
        let watch = MotionWatch::told_to(move |preference| told.send(preference).unwrap());
        the_options_change();
        drop(watch);
        the_options_change();
        assert_eq!(tells.try_iter().collect::<Vec<_>>(), [current(); 2]);
    }
}
