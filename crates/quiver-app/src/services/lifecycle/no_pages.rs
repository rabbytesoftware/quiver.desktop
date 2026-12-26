use tokio::sync::mpsc::unbounded_channel;

use crate::services::arrow_windows::{PageArgs, PageChannels, PageLauncher};
use crate::services::Result;

pub(super) struct NoPages;

impl PageLauncher for NoPages {
    fn launch(
        &self,
        _: &PageArgs,
    ) -> Result<PageChannels> {
        let (to_page, never_read) = unbounded_channel();
        let (never_speaks, from_page) = unbounded_channel();
        Ok(PageChannels {
            to_page,
            from_page,
            guard: Box::new((never_read, never_speaks)),
        })
    }
}
