use std::ffi::c_void;
use std::ptr;
use std::sync::{Mutex, PoisonError};

use windows::core::Result;
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE};
use windows::Win32::System::Power::{
    RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY,
};
use windows::Win32::UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC};

use crate::presence::Comeback;

type Tell = Box<dyn Fn(Comeback) + Send + Sync>;
type Listener = Mutex<Option<Tell>>;

pub struct Returns {
    registered: HPOWERNOTIFY,
    listener: &'static Listener,
}

impl Returns {
    pub(super) fn told_to(tell: impl Fn(Comeback) + Send + Sync + 'static) -> Result<Self> {
        let tell: Tell = Box::new(tell);
        let listener: &'static Listener = Box::leak(Box::new(Mutex::new(Some(tell))));
        let recipient = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(power_changed),
            Context: ptr::from_ref(listener).cast_mut().cast::<c_void>(),
        }));
        let asked = HANDLE(ptr::from_mut(recipient).cast::<c_void>());
        let registered =
            unsafe { RegisterSuspendResumeNotification(asked, DEVICE_NOTIFY_CALLBACK) }
                .inspect_err(|_| stop_listening(listener))?;
        Ok(Self {
            registered,
            listener,
        })
    }
}

impl Drop for Returns {
    fn drop(&mut self) {
        if let Err(error) = unsafe { UnregisterSuspendResumeNotification(self.registered) } {
            log::warn!("Windows goes on telling when the computer wakes: {error}");
        }
        stop_listening(self.listener);
    }
}

fn stop_listening(listener: &Listener) {
    listener
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
}

unsafe extern "system" fn power_changed(
    listener: *const c_void,
    change: u32,
    _setting: *const c_void,
) -> u32 {
    if change != PBT_APMRESUMEAUTOMATIC {
        return ERROR_SUCCESS.0;
    }
    let listener = unsafe { &*listener.cast::<Listener>() };
    if let Some(tell) = &*listener.lock().unwrap_or_else(PoisonError::into_inner) {
        tell(Comeback::Awake);
    }
    ERROR_SUCCESS.0
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn a_callback_after_the_end_finds_nobody_to_tell() {
        let told = Arc::<Mutex<Vec<Comeback>>>::default();
        let telling = Arc::clone(&told);
        let returns = Returns::told_to(move |comeback| telling.lock().unwrap().push(comeback));
        let returns = returns.unwrap();
        let listener = ptr::from_ref(returns.listener).cast::<c_void>();
        let wake = || unsafe { power_changed(listener, PBT_APMRESUMEAUTOMATIC, ptr::null()) };
        wake();
        drop(returns);
        wake();
        assert_eq!(*told.lock().unwrap(), [Comeback::Awake]);
    }
}
