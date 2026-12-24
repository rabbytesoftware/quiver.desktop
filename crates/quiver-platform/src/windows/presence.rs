use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
};

use crate::Result;

const GO_ON: BOOL = BOOL(1);

#[derive(Default)]
struct Found {
    in_sight: usize,
    minimised: usize,
}

pub(crate) fn is_seen() -> bool {
    let mut found = Found::default();
    let place = LPARAM(std::ptr::from_mut(&mut found) as isize);
    let was_read = unsafe { EnumWindows(Some(count_ours), place) }.is_ok();
    !was_read || found.in_sight > 0 || found.minimised == 0
}

pub(crate) fn on_return(_tell: impl Fn() + Send + Sync + 'static) -> Result<()> {
    Ok(())
}

unsafe extern "system" fn count_ours(
    window: HWND,
    place: LPARAM,
) -> BOOL {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    if process != std::process::id() || !unsafe { IsWindowVisible(window) }.as_bool() {
        return GO_ON;
    }
    let found = unsafe { &mut *(place.0 as *mut Found) };
    if unsafe { IsIconic(window) }.as_bool() {
        found.minimised += 1;
        return GO_ON;
    }
    found.in_sight += 1;
    GO_ON
}
