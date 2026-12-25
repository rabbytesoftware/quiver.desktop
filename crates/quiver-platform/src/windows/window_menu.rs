use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, SC_KEYMENU, WM_SYSCOMMAND};

use crate::{Error, Result};

const SPACE: isize = 0x20;

pub fn open_window_menu(window: isize) -> Result<()> {
    let window = HWND(window as *mut _);
    let by_key = WPARAM(SC_KEYMENU as usize);
    unsafe { PostMessageW(Some(window), WM_SYSCOMMAND, by_key, LPARAM(SPACE)) }
        .map_err(|error| Error::WindowMenu(error.to_string()))
}
