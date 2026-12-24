#[derive(Default)]
#[must_use]
pub struct OpenAlert(Option<Box<dyn FnOnce()>>);

impl OpenAlert {
    pub fn ended_by(end: impl FnOnce() + 'static) -> Self {
        Self(Some(Box::new(end)))
    }
}

impl Drop for OpenAlert {
    fn drop(&mut self) {
        if let Some(end) = self.0.take() {
            end();
        }
    }
}
