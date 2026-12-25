use std::collections::HashSet;

use crate::domain::{CollectionListItem, CollectionMedia};

#[derive(Default)]
pub struct AskedMedia {
    epoch: usize,
    namespaces: HashSet<String>,
}

impl AskedMedia {
    pub fn ask_again_since(
        &mut self,
        epoch: usize,
    ) {
        if self.epoch == epoch {
            return;
        }
        self.epoch = epoch;
        self.namespaces.clear();
    }

    pub fn next(
        &mut self,
        collections: &[CollectionListItem],
    ) -> Vec<String> {
        let namespaces = collections.iter().map(|item| item.namespace.clone());
        namespaces
            .filter(|namespace| self.namespaces.insert(namespace.clone()))
            .collect()
    }
}

pub fn give_media(
    collections: &mut [CollectionListItem],
    media_of: impl Fn(&str) -> Option<CollectionMedia>,
) {
    for collection in collections {
        if let Some(media) = media_of(&collection.namespace) {
            collection.media = media;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::slice;

    use super::super::tests::item;
    use super::*;

    #[test]
    fn each_collection_is_asked_once_until_the_list_is_read_anew() {
        let mut asked = AskedMedia::default();
        let list = ["a", "b"].map(item);
        let [a, b] = list.clone().map(|item| item.namespace);
        assert_eq!(asked.next(&list[..1]), slice::from_ref(&a));
        assert_eq!(asked.next(&list), slice::from_ref(&b));
        asked.ask_again_since(0);
        assert!(asked.next(&list).is_empty());
        asked.ask_again_since(1);
        assert_eq!(asked.next(&list), [a, b]);
    }

    #[test]
    fn a_collection_keeps_what_it_has_when_nothing_is_known() {
        let mut list = ["a", "b"].map(item);
        let known = CollectionMedia {
            icon: Some("icon.png".into()),
            banner: Some("banner.png".into()),
        };
        let first = list[0].namespace.clone();
        for media in [Some(known.clone()), None] {
            give_media(&mut list, |namespace| {
                media.clone().filter(|_| namespace == first)
            });
            let seen = list.clone().map(|item| item.media);
            assert_eq!(seen, [known.clone(), CollectionMedia::default()]);
        }
    }
}
