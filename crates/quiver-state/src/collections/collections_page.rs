use super::{collection_badge_label, sorted_collections};
use crate::domain::CollectionListItem;
use crate::i18n::Translator;
use crate::page_state::PageState;
use crate::queries::QueryState;
use crate::tile::TileInput;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectionsPage {
    pub state: PageState,
    pub cards: Vec<TileInput>,
}

impl CollectionsPage {
    pub fn of(
        read: &QueryState<Vec<CollectionListItem>>,
        translator: &Translator,
    ) -> Self {
        let Some(followed) = &read.data else {
            return Self {
                state: PageState::unread(read.error.is_some()),
                cards: Vec::new(),
            };
        };
        let state = match followed.is_empty() {
            true => PageState::Empty,
            false => PageState::Shown,
        };
        Self {
            state,
            cards: collection_cards(&sorted_collections(followed), translator),
        }
    }
}

pub fn collection_cards(
    collections: &[CollectionListItem],
    translator: &Translator,
) -> Vec<TileInput> {
    collections
        .iter()
        .map(|item| {
            let badge = collection_badge_label(translator, item.arrow_count);
            TileInput::from_collection_item(item, badge)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections::tests::item;

    #[test]
    fn what_was_read_stays_when_a_later_read_fails() {
        let translator = Translator::default();
        let both = vec![item("b"), item("A")];
        for (data, has_failed, state, names) in [
            (None, false, PageState::Loading, vec![]),
            (None, true, PageState::Failed, vec![]),
            (Some(vec![]), false, PageState::Empty, vec![]),
            (Some(both), true, PageState::Shown, vec!["A", "b"]),
        ] {
            let read = QueryState {
                data,
                error: has_failed.then(|| "refused".into()),
                loading: false,
            };
            let page = CollectionsPage::of(&read, &translator);
            let shown: Vec<&str> = page.cards.iter().map(|card| card.name.as_str()).collect();
            assert_eq!((page.state, shown), (state, names));
        }
    }
}
