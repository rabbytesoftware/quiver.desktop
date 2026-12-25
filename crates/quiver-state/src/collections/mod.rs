mod collections_page;
mod media;

use crate::domain::CollectionListItem;
use crate::i18n::{en::design, Translator};

pub use collections_page::{collection_cards, CollectionsPage};
pub use media::{give_media, AskedMedia};

fn collection_badge_label(
    tr: &Translator,
    arrow_count: usize,
) -> String {
    tr.t_count(design::COLLECTION_ARROWS, arrow_count)
}

pub fn sorted_collections(collections: &[CollectionListItem]) -> Vec<CollectionListItem> {
    let mut sorted = collections.to_vec();
    sorted.sort_by_key(|collection| (collection.name.to_lowercase(), collection.name.clone()));
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CollectionMedia;

    pub(super) fn item(name: &str) -> CollectionListItem {
        CollectionListItem {
            namespace: format!("github.com/x/{name}"),
            name: name.into(),
            description: String::new(),
            tags: vec![],
            followed: true,
            arrow_count: 1,
            media: CollectionMedia::default(),
        }
    }

    #[test]
    fn the_badge_counts_what_is_inside() {
        let tr = Translator::default();
        let labels = [0, 1, 3].map(|count| collection_badge_label(&tr, count));
        assert_eq!(labels, ["0 arrows", "1 arrow", "3 arrows"]);
    }

    #[test]
    fn sorted_by_name_ignoring_case() {
        let names: Vec<_> = sorted_collections(&[item("b"), item("A"), item("c")])
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, ["A", "b", "c"]);
    }
}
