use super::{HomeModel, HomeSection};
use crate::collections::collection_cards;
use crate::i18n::Translator;
use crate::tile::TileInput;

impl HomeModel {
    pub fn cards(
        &self,
        section: HomeSection,
        translator: &Translator,
    ) -> Vec<TileInput> {
        match section {
            HomeSection::Continue => {
                let recents = self.recents.iter();
                recents.map(TileInput::from_arrow_entry).collect()
            }
            HomeSection::Library => {
                let library = self.library_preview.iter();
                library.map(TileInput::from_arrow_entry).collect()
            }
            HomeSection::Popular => {
                let listed = self.popular.preview.iter();
                listed.map(TileInput::from_listed).collect()
            }
            HomeSection::Collections => collection_cards(&self.collections, translator),
            HomeSection::Skeleton => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CollectionListItem, CollectionMedia};
    use crate::home::PopularShelf;
    use crate::library::fixtures::entry;
    use crate::library::ListedArrow;
    use crate::search::relevance::fixtures::entry as found;

    #[test]
    fn each_shelf_has_the_cards_of_what_stands_on_it() {
        let listed = ListedArrow {
            found: found("popular", "Popular"),
            row: None,
        };
        let collection = CollectionListItem {
            namespace: "followed".into(),
            name: "Followed".into(),
            description: String::new(),
            tags: Vec::new(),
            followed: true,
            arrow_count: 1,
            media: CollectionMedia::default(),
        };
        let model = HomeModel {
            recents: vec![entry("used", "Used")],
            popular: PopularShelf {
                preview: vec![listed],
                ..PopularShelf::default()
            },
            library_preview: vec![entry("kept", "Kept")],
            collections: vec![collection],
            ..HomeModel::default()
        };
        for (section, names) in [
            (HomeSection::Continue, vec!["Used"]),
            (HomeSection::Popular, vec!["Popular"]),
            (HomeSection::Skeleton, vec![]),
            (HomeSection::Library, vec!["Kept"]),
            (HomeSection::Collections, vec!["Followed"]),
        ] {
            let cards = model.cards(section, &Translator::default());
            let shown: Vec<_> = cards.iter().map(|card| card.name.as_str()).collect();
            assert_eq!(shown, names, "{section:?}");
        }
    }
}
