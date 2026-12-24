use windows::core::PCWSTR;
use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SSHORTTIME};

const LONGEST: usize = 80;

pub(super) fn time_format() -> Option<String> {
    let mut format = [0; LONGEST];
    let this_user = PCWSTR::null();
    let written = unsafe { GetLocaleInfoEx(this_user, LOCALE_SSHORTTIME, Some(&mut format)) };
    let length = usize::try_from(written).ok()?.checked_sub(1)?;
    Some(String::from_utf16_lossy(format.get(..length)?))
}
