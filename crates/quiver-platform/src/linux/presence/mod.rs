mod waking;
mod windows_in_sight;

use crate::Result;

pub(crate) fn is_seen() -> bool {
    windows_in_sight::is_any_in_sight().unwrap_or(true)
}

pub(crate) fn on_return(tell: impl Fn() + Send + 'static) -> Result<()> {
    waking::on_waking(tell)
}
