use std::sync::Mutex;

use crate::remote::{AddressBook, HttpsOnly};
use crate::Result;

#[derive(Default)]
pub(crate) struct Book {
    moves: Mutex<Vec<String>>,
    pub https_only: HttpsOnly,
}

impl Book {
    pub fn moves(&self) -> Vec<String> {
        self.moves.lock().unwrap().clone()
    }
}

impl AddressBook for Book {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()> {
        self.moves.lock().unwrap().push(address.to_owned());
        Ok(())
    }

    fn https_only(&self) -> &HttpsOnly {
        &self.https_only
    }
}
