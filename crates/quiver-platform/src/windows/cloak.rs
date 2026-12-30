use std::ffi::c_void;
use std::ptr;

use windows::core::BOOL;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_CLOAK};

use crate::{Error, Result};

const WORN: BOOL = BOOL(1);
const OFF: BOOL = BOOL(0);

pub struct Cloak {
    window: isize,
}

impl Cloak {
    pub fn over(window: isize) -> Result<Self> {
        put(window, WORN)?;
        Ok(Self { window })
    }

    pub fn take_off(self) -> Result<()> {
        put(self.window, OFF)
    }
}

fn put(
    window: isize,
    cloak: BOOL,
) -> Result<()> {
    let value: *const c_void = ptr::from_ref(&cloak).cast();
    let size = size_of::<BOOL>() as u32;
    unsafe { DwmSetWindowAttribute(HWND(window as *mut _), DWMWA_CLOAK, value, size) }
        .map_err(|error| Error::Cloak(error.to_string()))
}
