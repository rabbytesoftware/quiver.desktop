use std::sync::Mutex;

use crate::remote::AddressBook;
use crate::Result;

#[derive(Default)]
pub(crate) struct Book(Mutex<Vec<String>>);

impl Book {
    pub fn moves(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

impl AddressBook for Book {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()> {
        self.0.lock().unwrap().push(address.to_owned());
        Ok(())
    }
}
