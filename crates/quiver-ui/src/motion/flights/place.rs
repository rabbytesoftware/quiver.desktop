use gpui::SharedString;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    exact: SharedString,
    kind: SharedString,
}

impl Place {
    pub fn new(
        exact: impl Into<SharedString>,
        kind: impl Into<SharedString>,
    ) -> Self {
        Self {
            exact: exact.into(),
            kind: kind.into(),
        }
    }

    pub(super) fn is_like(
        &self,
        other: &Self,
    ) -> bool {
        self.kind.eq_ignore_ascii_case(&other.kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_make_no_other_arrow_but_another_exact_place() {
        let place = Place::new("Acme/Game@v1", "Acme/Game");
        for (exact, kind, is_like) in [
            ("acme/game@v1", "acme/game", true),
            ("acme/other", "acme/other", false),
        ] {
            let other = Place::new(exact, kind);
            assert_eq!((place.is_like(&other), place == other), (is_like, false));
        }
    }
}
