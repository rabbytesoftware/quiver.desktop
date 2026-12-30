use super::{PageArgs, PageChannels};
use crate::services::Result;

pub trait PageLauncher: Send + Sync {
    fn launch(
        &self,
        args: &PageArgs,
    ) -> Result<PageChannels>;
}
