use std::sync::Arc;

use tokio::sync::Mutex;

use super::listing::Listing;
use crate::remote::{AddressBook, HttpsOnly};
use crate::Result;

#[derive(Clone)]
pub(super) struct MovedAddress {
    pub id: String,
    pub switching: Arc<Mutex<()>>,
    pub https_only: Arc<HttpsOnly>,
    pub listing: Arc<Listing>,
}

impl MovedAddress {
    async fn tell(self) {
        let _no_switch_is_under_way = self.switching.lock().await;
        self.listing.tell().await;
    }
}

impl AddressBook for MovedAddress {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()> {
        self.listing.remotes.move_to(&self.id, address)?;
        log::info!("[remote] {} moved to https", self.id);
        tokio::spawn(self.clone().tell());
        Ok(())
    }

    fn https_only(&self) -> &HttpsOnly {
        &self.https_only
    }
}
