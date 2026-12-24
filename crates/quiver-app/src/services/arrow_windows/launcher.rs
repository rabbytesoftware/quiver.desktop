use super::{HelperArgs, HelperLink};
use crate::services::Result;

pub trait HelperLauncher: Send + Sync {
    fn launch(
        &self,
        args: &HelperArgs,
    ) -> Result<HelperLink>;
}
