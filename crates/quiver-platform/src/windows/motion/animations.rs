use std::ptr;

use windows::core::{Result, BOOL};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::motion::MotionPreference;

const CHANGES_NOTHING: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);

pub(super) fn wanted_now() -> Result<MotionPreference> {
    let mut is_animated = BOOL::default();
    let place = ptr::from_mut(&mut is_animated).cast();
    unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(place), CHANGES_NOTHING)?;
    }
    Ok(MotionPreference::animated(is_animated.as_bool()))
}
