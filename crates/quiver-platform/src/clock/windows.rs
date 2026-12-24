use std::io::Error as IoError;

use windows::core::PCWSTR;
use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SSHORTTIME};

use crate::{Error, Result};

const LONGEST: usize = 80;

pub(super) fn time_format() -> Result<String> {
    let mut format = [0; LONGEST];
    let this_user = PCWSTR::null();
    let written = unsafe { GetLocaleInfoEx(this_user, LOCALE_SSHORTTIME, Some(&mut format)) };
    let length = usize::try_from(written).unwrap_or_default();
    let written = length
        .checked_sub(1)
        .and_then(|length| format.get(..length));
    match written {
        Some(written) => Ok(String::from_utf16_lossy(written)),
        None => Err(Error::TimeFormat(IoError::last_os_error().to_string())),
    }
}
