use super::core_process::CoreProcess;
use crate::Result;

pub(super) trait StartsCore: Send + Sync {
    fn start(&self) -> Result<Box<dyn CoreProcess>>;
}
