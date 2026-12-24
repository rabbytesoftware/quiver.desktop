use super::identity_of;
use crate::store::ArrowStore;

pub struct Stay {
    arrows: ArrowStore,
    asked: String,
    has_begun: bool,
}

impl Stay {
    pub fn of(
        arrows: ArrowStore,
        asked: &str,
    ) -> Self {
        let mut stay = Self {
            arrows,
            asked: asked.into(),
            has_begun: false,
        };
        stay.look_again();
        stay
    }

    fn has_a_row(&self) -> bool {
        let identity = identity_of(&self.arrows, &self.asked);
        self.arrows.entry(&identity).is_some()
    }

    pub fn look_again(&mut self) {
        self.has_begun |= self.has_a_row();
    }

    pub fn is_over(&self) -> bool {
        self.has_begun && self.arrows.was_read() && !self.has_a_row()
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
}
