use super::Streams;

#[derive(Default)]
pub(super) struct Lifecycle {
    pub(super) start_pending: u32,
    pub(super) streams: Option<Streams>,
}
