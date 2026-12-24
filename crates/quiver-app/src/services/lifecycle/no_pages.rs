use crate::services::arrow_windows::{PageArgs, PageChannels, PageLauncher};
use crate::services::{Error, Result};

pub(super) struct NoPages;

impl PageLauncher for NoPages {
    fn launch(
        &self,
        _: &PageArgs,
    ) -> Result<PageChannels> {
        Err(Error::Page("there is no window to show the page in".into()))
    }
}
