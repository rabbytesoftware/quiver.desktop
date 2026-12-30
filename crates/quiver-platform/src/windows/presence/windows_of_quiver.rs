use windows::core::{Result, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
};

const GO_ON: BOOL = BOOL(1);

pub(super) fn are_minimised() -> Result<Vec<bool>> {
    let mut minimised = Vec::new();
    let place = LPARAM(std::ptr::from_mut(&mut minimised) as isize);
    unsafe { EnumWindows(Some(add_ours), place) }?;
    Ok(minimised)
}

unsafe extern "system" fn add_ours(
    window: HWND,
    place: LPARAM,
) -> BOOL {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    if process != std::process::id() || !unsafe { IsWindowVisible(window) }.as_bool() {
        return GO_ON;
    }
    let minimised = unsafe { &mut *(place.0 as *mut Vec<bool>) };
    minimised.push(unsafe { IsIconic(window) }.as_bool());
    GO_ON
}
