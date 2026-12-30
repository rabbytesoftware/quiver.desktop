use std::sync::Arc;

use tokio::sync::oneshot::{channel, Receiver, Sender};

use crate::remote::{AddressBook, HttpsOnly};
use crate::Result;

pub(crate) struct LeavingBook {
    https_only: Arc<HttpsOnly>,
    left: Option<Sender<()>>,
}

impl LeavingBook {
    pub fn about(https_only: &Arc<HttpsOnly>) -> (Self, Receiver<()>) {
        let (left, has_left) = channel();
        let book = Self {
            https_only: Arc::clone(https_only),
            left: Some(left),
        };
        (book, has_left)
    }
}

impl AddressBook for LeavingBook {
    fn moved_to(
        &self,
        _address: &str,
    ) -> Result<()> {
        Ok(())
    }

    fn https_only(&self) -> &HttpsOnly {
        &self.https_only
    }
}

impl Drop for LeavingBook {
    fn drop(&mut self) {
        if let Some(left) = self.left.take() {
            left.send(()).ok();
        }
    }
}
