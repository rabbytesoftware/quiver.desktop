pub(in crate::local::sidecar) trait CoreProcess: Send {
    fn is_running(&mut self) -> bool;
    fn kill(&mut self);
}
