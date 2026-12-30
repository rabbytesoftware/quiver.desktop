use webview2_com::take_pwstr;
use windows::core::{Result, PWSTR};

pub(super) fn text(read: impl FnOnce(*mut PWSTR) -> Result<()>) -> Result<String> {
    let mut place = PWSTR::null();
    read(&mut place)?;
    Ok(take_pwstr(place))
}
