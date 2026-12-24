use crate::Result;

pub trait AddressBook: Send + Sync {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()>;
}
