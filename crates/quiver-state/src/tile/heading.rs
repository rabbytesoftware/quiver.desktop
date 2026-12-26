use super::{build_tile, TileBadgeKind, TileInput};
use crate::i18n::{en::design, Params, Translator};

pub fn heading(
    card: &TileInput,
    translator: &Translator,
) -> Option<String> {
    card.page_of.as_ref()?;
    let tile = build_tile(card);
    let badge = tile.badge?;
    let with_version = |key| {
        let version = Params::new().with("version", tile.version.clone());
        Some(translator.t_with(key, &version))
    };
    match &badge.kind {
        TileBadgeKind::NotInstalled => None,
        TileBadgeKind::Installed => with_version(design::TILE_INSTALLED_VERSION),
        TileBadgeKind::Update => with_version(design::TILE_UPDATE_VERSION),
        TileBadgeKind::Custom(_) => None,
        _ => Some(badge.text(translator)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ArrowState;
    use crate::tile::BadgePolicy;

    #[test]
    fn a_card_on_an_apps_page_says_what_you_have_of_the_extension() {
        for (state, expected) in [
            (ArrowState::Ready, Some("Installed · v2")),
            (ArrowState::Outdated, Some("Update available · v2")),
            (ArrowState::Installing, Some("Installing…")),
            (ArrowState::Absent, None),
        ] {
            let card = TileInput {
                state: Some(state),
                version: "v2".into(),
                user_installed: state != ArrowState::Absent,
                policy: BadgePolicy::WithLibraryState,
                page_of: Some("github.com/x/app".into()),
                ..TileInput::arrow("github.com/x/theme@v2", "Theme")
            };
            let said = heading(&card, &Translator::default());
            assert_eq!(said.as_deref(), expected, "{state:?}");
            let elsewhere = TileInput {
                page_of: None,
                ..card
            };
            assert_eq!(heading(&elsewhere, &Translator::default()), None);
        }
    }
}
