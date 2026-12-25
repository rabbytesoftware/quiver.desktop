use std::ptr;

use windows::core::Result;
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SystemParametersInfoW, SM_REMOTESESSION, SPI_GETHIGHCONTRAST,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};
use windows::UI::ViewManagement::UISettings;

use crate::behind_windows::Glass;

const CHANGES_NOTHING: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
const NOT_REMOTE: i32 = 0;

pub(super) fn seen_by(settings: &UISettings) -> Result<Glass> {
    let is_stopped = !settings.AdvancedEffectsEnabled()? || is_high_contrast()? || is_remote();
    match is_stopped {
        true => Ok(Glass::Missing),
        false => Ok(Glass::Drawn),
    }
}

fn is_high_contrast() -> Result<bool> {
    let size = size_of::<HIGHCONTRASTW>() as u32;
    let mut contrast = HIGHCONTRASTW {
        cbSize: size,
        ..HIGHCONTRASTW::default()
    };
    let place = ptr::from_mut(&mut contrast).cast();
    unsafe {
        SystemParametersInfoW(SPI_GETHIGHCONTRAST, size, Some(place), CHANGES_NOTHING)?;
    }
    Ok(contrast.dwFlags.contains(HCF_HIGHCONTRASTON))
}

fn is_remote() -> bool {
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != NOT_REMOTE }
}
