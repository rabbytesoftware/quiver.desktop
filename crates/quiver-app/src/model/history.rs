use super::card_opening::{OpenedCard, Visit};
use super::route::Route;

#[derive(Debug)]
pub struct History {
    entries: Vec<Visit>,
    index: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::from(Route::Home)
    }
}

impl From<Route> for History {
    fn from(route: Route) -> Self {
        Self {
            entries: vec![route.into()],
            index: 0,
        }
    }
}

impl History {
    pub fn current(&self) -> &Route {
        &self.entries[self.index].route
    }

    pub fn opened_card(&self) -> Option<&OpenedCard> {
        self.entries[self.index].card.as_ref()
    }

    pub fn previous(&self) -> Option<&Route> {
        self.index
            .checked_sub(1)
            .map(|index| &self.entries[index].route)
    }

    pub fn icon_of_the_previous(&self) -> Option<&str> {
        let previous = self.index.checked_sub(1)?;
        self.entries[previous].icon.as_deref()
    }

    pub fn can_go_back(&self) -> bool {
        self.index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    pub(super) fn keep_icon(
        &mut self,
        icon: &str,
    ) {
        self.entries[self.index].icon = Some(icon.to_owned());
    }

    pub(super) fn push(
        &mut self,
        visit: impl Into<Visit>,
    ) {
        let visit = visit.into();
        if *self.current() == visit.route {
            return;
        }
        self.entries.truncate(self.index + 1);
        self.entries.push(visit);
        self.index += 1;
    }

    pub fn replace(
        &mut self,
        route: Route,
    ) -> bool {
        if *self.current() == route {
            return false;
        }
        self.entries[self.index] = route.into();
        true
    }

    pub fn back(&mut self) -> bool {
        let moved = self.can_go_back();
        if moved {
            self.index -= 1;
        }
        moved
    }

    pub fn forward(&mut self) -> bool {
        let moved = self.can_go_forward();
        if moved {
            self.index += 1;
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_before_is_the_one_back_goes_to() {
        let mut history = History::default();
        assert_eq!(history.previous(), None);
        history.push(Route::Library);
        history.push(Route::Downloads);
        assert_eq!(history.previous(), Some(&Route::Library));
        history.back();
        assert_eq!(history.previous(), Some(&Route::Home));
    }

    #[test]
    fn push_dedupes_and_truncates_the_forward_entries() {
        let mut h = History::default();
        h.push(Route::Home);
        assert!(!h.can_go_back());
        h.push(Route::Library);
        h.push(Route::Downloads);
        assert!(h.back());
        assert_eq!(h.current(), &Route::Library);
        h.push(Route::Collections);
        assert!(!h.can_go_forward());
        assert!(h.back() && h.back());
        assert!(!h.back());
        assert_eq!(h.current(), &Route::Home);
    }

    #[test]
    fn a_page_keeps_the_card_it_was_opened_from() {
        let card = OpenedCard::example("github.com/a/b", "library.tile.github.com/a/b");
        let mut history = History::default();
        history.push(Route::Library);
        history.push(card.clone());
        assert_eq!(history.current(), &Route::arrow("github.com/a/b"));
        assert_eq!(history.opened_card(), Some(&card));
        history.back();
        assert_eq!(history.opened_card(), None);
        history.forward();
        assert_eq!(history.opened_card(), Some(&card));
    }

    #[test]
    fn a_page_keeps_the_icon_that_was_known_of_it() {
        let card = OpenedCard {
            icon: Some("card.png".into()),
            ..OpenedCard::example("github.com/a/b", "library.tile.github.com/a/b")
        };
        let mut history = History::default();
        history.push(card);
        history.push(Route::Library);
        assert_eq!(history.icon_of_the_previous(), Some("card.png"));
        history.back();
        history.keep_icon("page.png");
        history.forward();
        assert_eq!(history.icon_of_the_previous(), Some("page.png"));
        history.push(Route::Downloads);
        assert_eq!(history.icon_of_the_previous(), None);
    }

    #[test]
    fn replace_keeps_the_depth() {
        let mut h = History::default();
        h.push(Route::Search { query: "a".into() });
        assert!(h.replace(Route::Search { query: "ab".into() }));
        assert!(h.back());
        assert_eq!(h.current(), &Route::Home);
    }
}
