use super::CoreProcess;
use crate::Result;

pub(in crate::local::sidecar) trait StartsCore: Send + Sync {
    fn start(&self) -> Result<Box<dyn CoreProcess>>;
}
