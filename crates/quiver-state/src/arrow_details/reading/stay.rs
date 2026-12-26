use super::identity_of;
use crate::store::ArrowStore;

pub struct Stay {
    arrows: ArrowStore,
    asked: String,
    row: Option<String>,
}

impl Stay {
    pub fn of(
        arrows: ArrowStore,
        asked: &str,
    ) -> Self {
        let mut stay = Self {
            arrows,
            asked: asked.into(),
            row: None,
        };
        stay.look_again();
        stay
    }

    fn row_now(&self) -> Option<String> {
        let identity = identity_of(&self.arrows, &self.asked);
        self.arrows.entry(&identity).map(|entry| entry.namespace)
    }

    pub fn look_again(&mut self) {
        self.row = self.row_now().or_else(|| self.row.take());
    }

    pub fn is_over(&self) -> bool {
        let Some(row) = &self.row else {
            return false;
        };
        let last = identity_of(&self.arrows, row);
        self.row_now().is_none() && self.arrows.is_without(&last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::ArrowCatalogRecord;

    fn row(namespace: &str) -> ArrowCatalogRecord {
        ArrowCatalogRecord {
            namespace: namespace.into(),
            ..ArrowCatalogRecord::default()
        }
    }

    #[test]
    fn a_stay_ends_when_the_row_goes_and_not_when_another_takes_its_place() {
        let arrows = ArrowStore::default();
        let mut stay = Stay::of(arrows.clone(), "game@v1");
        let mut is_over_with = |rows: &[ArrowCatalogRecord]| {
            arrows.set_catalog(rows);
            stay.look_again();
            stay.is_over()
        };
        assert!(!is_over_with(&[row("tool@v1")]));
        assert!(!is_over_with(&[row("game@v1")]));
        arrows.follow_replacement("game@v1", "game@v2");
        assert!(!is_over_with(&[row("game@v2")]));
        assert!(is_over_with(&[row("tool@v1")]));
    }

    #[test]
    fn it_ends_after_a_read_that_failed_but_not_before_the_library_is_read_at_all() {
        let arrows = ArrowStore::default();
        arrows.set_catalog(&[row("game@v1")]);
        let stay = Stay::of(arrows.clone(), "game@v1");
        arrows.set_catalog_error();
        assert!(!stay.is_over());
        arrows.show_rows(&[]);
        assert!(stay.is_over());
        arrows.reset();
        assert!(!stay.is_over());
        arrows.set_catalog_error();
        assert!(!stay.is_over());
    }

    #[test]
    fn a_row_that_a_frame_brings_after_a_failed_read_counts_when_it_goes() {
        for asked in ["github.com/a/game@v1", "github.com/a/game"] {
            let (tool, game) = (row("github.com/a/tool@v1"), row("github.com/a/game@v1"));
            let arrows = ArrowStore::default();
            arrows.set_catalog(std::slice::from_ref(&game));
            let mut stay = Stay::of(arrows.clone(), asked);
            arrows.reset();
            arrows.set_catalog_error();
            let mut is_over_with = |rows: &[ArrowCatalogRecord]| {
                arrows.show_rows(rows);
                stay.look_again();
                stay.is_over()
            };
            assert!(!is_over_with(std::slice::from_ref(&tool)), "{asked}");
            assert!(!is_over_with(&[tool.clone(), game]), "{asked}");
            assert!(is_over_with(&[tool]), "{asked}");
        }
    }
}
