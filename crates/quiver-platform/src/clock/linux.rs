use std::ffi::CStr;

pub(super) fn time_format() -> Option<String> {
    unsafe {
        let locale = libc::newlocale(libc::LC_TIME_MASK, c"".as_ptr(), std::ptr::null_mut());
        if locale.is_null() {
            return None;
        }
        let format = CStr::from_ptr(libc::nl_langinfo_l(libc::T_FMT, locale));
        let format = format.to_string_lossy().into_owned();
        libc::freelocale(locale);
        Some(format)
    }
}
