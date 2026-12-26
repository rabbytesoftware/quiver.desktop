pub trait FrameSink: Send + Sync + 'static {
    fn send(
        &self,
        frame: String,
    );
}
