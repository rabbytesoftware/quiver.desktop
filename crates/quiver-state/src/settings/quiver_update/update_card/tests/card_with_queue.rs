use std::ops::{Deref, DerefMut};

use super::*;
use crate::domain::DownloadQueue;
use crate::downloads::DownloadStore;

const HOST: &str = "local";

#[derive(Default)]
pub struct CardWithQueue {
    card: UpdateCard,
    downloads: DownloadStore,
}

impl CardWithQueue {
    pub fn hears(
        &mut self,
        jobs: Vec<DownloadJob>,
    ) {
        let queue = DownloadQueue {
            paused: false,
            jobs,
        };
        self.downloads.set_queue(HOST, queue);
        let (closed, tr) = (BTreeSet::new(), Translator::default());
        let downloads = self.downloads.of(HOST);
        self.card.hear(Some(&downloads), &closed, |_| None, &tr);
    }
}

impl Deref for CardWithQueue {
    type Target = UpdateCard;

    fn deref(&self) -> &UpdateCard {
        &self.card
    }
}

impl DerefMut for CardWithQueue {
    fn deref_mut(&mut self) -> &mut UpdateCard {
        &mut self.card
    }
}
