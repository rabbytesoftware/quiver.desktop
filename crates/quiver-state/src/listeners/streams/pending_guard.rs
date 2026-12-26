use super::Listening;

pub(super) struct PendingGuard<'a>(&'a Listening);

impl<'a> PendingGuard<'a> {
    pub(super) fn new(inner: &'a Listening) -> Self {
        inner.lifecycle().start_pending += 1;
        Self(inner)
    }
}

impl Drop for PendingGuard<'_> {
    fn drop(&mut self) {
        self.0.lifecycle().start_pending -= 1;
    }
}
