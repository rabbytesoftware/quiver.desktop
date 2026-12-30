#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StreamState {
    #[default]
    Idle,
    Connecting,
    Live,
    Reconnecting,
}
