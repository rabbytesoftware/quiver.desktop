#[derive(Default)]
#[must_use]
pub struct OpenNotice(Option<Box<dyn FnOnce()>>);

impl OpenNotice {
    pub fn ended_by(end: impl FnOnce() + 'static) -> Self {
        Self(Some(Box::new(end)))
    }
}

impl Drop for OpenNotice {
    fn drop(&mut self) {
        if let Some(end) = self.0.take() {
            end();
        }
    }
}
