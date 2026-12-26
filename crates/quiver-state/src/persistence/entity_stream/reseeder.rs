use std::sync::Weak;

use super::StreamInner;

#[derive(Clone)]
pub struct Reseeder(pub(super) Weak<StreamInner>);

impl Reseeder {
    pub fn reseed(&self) {
        if let Some(inner) = self.0.upgrade() {
            inner.request_reseed();
        }
    }
}
