#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathState {
    Ready,
    Restart,
    Setup,
}
