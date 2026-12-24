use std::ffi::c_void;
use std::ptr;

use windows::core::Result;
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE};
use windows::Win32::System::Power::{
    RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY,
};
use windows::Win32::UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC};

use crate::presence::Comeback;

type Tell = Box<dyn Fn(Comeback) + Send + Sync>;

pub struct Returns {
    registered: HPOWERNOTIFY,
    _recipient: Box<DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS>,
    _tell: Box<Tell>,
}

impl Returns {
    pub(super) fn told_to(tell: impl Fn(Comeback) + Send + Sync + 'static) -> Result<Self> {
        let tell: Box<Tell> = Box::new(Box::new(tell));
        let mut recipient = Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(power_changed),
            Context: ptr::from_ref::<Tell>(&tell).cast_mut().cast::<c_void>(),
        });
        let asked = HANDLE(ptr::from_mut(&mut *recipient).cast::<c_void>());
        let registered =
            unsafe { RegisterSuspendResumeNotification(asked, DEVICE_NOTIFY_CALLBACK) }?;
        Ok(Self {
            registered,
            _recipient: recipient,
            _tell: tell,
        })
    }
}

impl Drop for Returns {
    fn drop(&mut self) {
        let _nothing_left_to_do = unsafe { UnregisterSuspendResumeNotification(self.registered) };
    }
}

unsafe extern "system" fn power_changed(
    tell: *const c_void,
    change: u32,
    _setting: *const c_void,
) -> u32 {
    if change == PBT_APMRESUMEAUTOMATIC {
        let tell = unsafe { &*tell.cast::<Tell>() };
        tell(Comeback::Awake);
    }
    ERROR_SUCCESS.0
}
