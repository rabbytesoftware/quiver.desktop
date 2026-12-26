use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

const MOST_PAGES_OF_AN_ARROW: usize = 100;
const SLASHES_BEFORE_A_PAGE: usize = 3;

type Pages = HashMap<String, HashSet<String>>;

#[derive(Default)]
pub(super) struct RefusedPages(Mutex<Pages>);

impl RefusedPages {
    pub fn add(
        &self,
        page: &str,
    ) {
        let mut arrows = self.pages();
        let pages = arrows.entry(arrow_of(page).to_owned()).or_default();
        if pages.len() < MOST_PAGES_OF_AN_ARROW {
            pages.insert(page.to_owned());
        }
    }

    pub fn holds(
        &self,
        page: &str,
    ) -> bool {
        self.pages()
            .get(arrow_of(page))
            .is_some_and(|pages| pages.len() == MOST_PAGES_OF_AN_ARROW || pages.contains(page))
    }

    fn pages(&self) -> MutexGuard<'_, Pages> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn arrow_of(page: &str) -> &str {
    let end = page.match_indices('/').nth(SLASHES_BEFORE_A_PAGE);
    end.map_or(page, |(end, _)| &page[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_refused_alone() {
        let refused = RefusedPages::default();
        refused.add("/v0/ui/chat/a");
        for (page, wanted) in [
            ("/v0/ui/chat/a", true),
            ("/v0/ui/chat/b", false),
            ("/v0/ui/chat", false),
            ("/v0/ui/game/a", false),
            ("/v0/arrow", false),
        ] {
            assert_eq!(refused.holds(page), wanted, "{page}");
        }
    }

    #[test]
    fn an_arrow_with_too_many_of_them_is_refused_as_a_whole_and_no_other() {
        let refused = RefusedPages::default();
        for page in 0..=MOST_PAGES_OF_AN_ARROW {
            assert!(!refused.holds("/v0/ui/chat/new") || page == MOST_PAGES_OF_AN_ARROW);
            refused.add(&format!("/v0/ui/chat/{page}"));
        }
        assert!(refused.holds("/v0/ui/chat/new"));
        assert!(!refused.holds("/v0/ui/game/new"));
        assert_eq!(refused.pages()["/v0/ui/chat"].len(), MOST_PAGES_OF_AN_ARROW);
    }
}
