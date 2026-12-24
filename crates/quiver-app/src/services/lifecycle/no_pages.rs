use crate::services::arrow_windows::{HelperArgs, HelperLauncher, HelperLink};
use crate::services::{Error, Result};

pub(super) struct NoPages;

impl HelperLauncher for NoPages {
    fn launch(
        &self,
        _: &HelperArgs,
    ) -> Result<HelperLink> {
        Err(Error::Helper(
            "there is no window to show the page in".into(),
        ))
    }
}
