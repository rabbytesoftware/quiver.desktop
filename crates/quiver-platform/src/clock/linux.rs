use std::ffi::CStr;
use std::io::Error as IoError;

use crate::{Error, Result};

pub(super) fn time_format() -> Result<String> {
    unsafe {
        let locale = libc::newlocale(libc::LC_TIME_MASK, c"".as_ptr(), std::ptr::null_mut());
        if locale.is_null() {
            return Err(Error::TimeFormat(IoError::last_os_error().to_string()));
        }
        let format = CStr::from_ptr(libc::nl_langinfo_l(libc::T_FMT, locale));
        let format = format.to_string_lossy().into_owned();
        libc::freelocale(locale);
        Ok(format)
    }
}
