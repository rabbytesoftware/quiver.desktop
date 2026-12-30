use std::collections::{HashMap, HashSet};

use crate::domain::{CollectionListItem, CollectionMedia};

#[derive(Default)]
pub struct KnownMedia {
    epoch: usize,
    asked: HashSet<String>,
    media: HashMap<String, CollectionMedia>,
}

impl KnownMedia {
    pub fn of(collections: Vec<CollectionListItem>) -> Self {
        let mut known = Self::default();
        known.learn(
            collections
                .into_iter()
                .map(|item| (item.namespace, item.media)),
        );
        known
    }

    pub fn ask_again_since(
        &mut self,
        epoch: usize,
    ) {
        if self.epoch == epoch {
            return;
        }
        self.epoch = epoch;
        self.asked.clear();
    }

    pub fn not_asked(
        &self,
        collections: &[CollectionListItem],
    ) -> Vec<String> {
        let namespaces = collections.iter().map(|item| &item.namespace);
        namespaces
            .filter(|namespace| !self.asked.contains(*namespace))
            .cloned()
            .collect()
    }

    pub fn note_asked(
        &mut self,
        namespaces: &[String],
    ) {
        self.asked.extend(namespaces.iter().cloned());
    }

    pub fn learn(
        &mut self,
        read: impl IntoIterator<Item = (String, CollectionMedia)>,
    ) {
        self.media.extend(read);
    }

    pub fn completed(
        &self,
        collections: &[CollectionListItem],
    ) -> Vec<CollectionListItem> {
        let completed = |item: &CollectionListItem| CollectionListItem {
            media: self
                .media
                .get(&item.namespace)
                .unwrap_or(&item.media)
                .clone(),
            ..item.clone()
        };
        collections.iter().map(completed).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::item;
    use super::*;

    #[test]
    fn each_collection_is_asked_once_until_the_list_is_due_again() {
        let mut known = KnownMedia::default();
        let list = ["a", "b"].map(item);
        let [a, b] = list.clone().map(|item| item.namespace);
        known.note_asked(std::slice::from_ref(&a));
        assert_eq!(known.not_asked(&list), std::slice::from_ref(&b));
        known.ask_again_since(0);
        assert_eq!(known.not_asked(&list), std::slice::from_ref(&b));
        known.ask_again_since(1);
        assert_eq!(known.not_asked(&list), [a, b]);
    }

    #[test]
    fn a_list_gets_what_is_known_and_else_keeps_what_it_has() {
        let media = |banner: &str| CollectionMedia {
            icon: None,
            banner: Some(banner.into()),
        };
        let mut list = ["a", "b"].map(item);
        list[1].media = media("own.png");
        let mut read = list[0].clone();
        read.media = media("read.png");
        let completed = KnownMedia::of(vec![read]).completed(&list);
        let seen: Vec<_> = completed.into_iter().map(|item| item.media).collect();
        assert_eq!(seen, [media("read.png"), media("own.png")]);
    }
}
