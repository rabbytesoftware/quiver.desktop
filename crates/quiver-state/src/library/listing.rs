use super::rows::row_named;
use crate::arrow_details::unfit::is_unfit;
use crate::domain::{ArrowEntry, SearchEntry};

pub fn is_listed(
    found: &SearchEntry,
    library: &[ArrowEntry],
    only_for: Option<&str>,
) -> bool {
    let fits = only_for.is_none_or(|platform| !is_unfit(&found.compatible_os, platform));
    fits || row_named(library, &found.namespace).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::fixtures::plain;
    use crate::search::relevance::fixtures::entry;

    const GAME: &str = "github.com/acme/game";
    const LINUX: &str = "linux/amd64";
    const MAC: &str = "darwin/arm64";

    #[test]
    fn only_what_is_known_not_to_fit_and_is_not_in_the_library_is_left_out() {
        let kept = [plain("github.com/acme/game@stable")];
        for (made_for, library, only_for, expected) in [
            (&[LINUX][..], &[][..], Some(MAC), false),
            (&[LINUX], &[], Some(LINUX), true),
            (&[LINUX], &[], None, true),
            (&[], &[], Some(MAC), true),
            (&[LINUX], &kept[..], Some(MAC), true),
        ] {
            let found = SearchEntry {
                compatible_os: made_for.iter().map(|name| (*name).into()).collect(),
                ..entry(GAME, "Game")
            };
            let listed = is_listed(&found, library, only_for);
            assert_eq!(listed, expected, "{made_for:?} {only_for:?}");
        }
    }
}
