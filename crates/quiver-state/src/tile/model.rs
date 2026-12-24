//! Everything a tile needs: art, badge, caption, hover content and hover action.

mod drawn_art;
mod hover_content;
mod reveal_facts;
mod tile_action;
mod tile_art;
mod tile_input;
mod tile_kind;

use super::badge::{badge_for, TileBadge, TileBadgeKind};
use super::{CardButton, TileCorner};
use crate::arrow_details::actions::ArrowActionKind;
use crate::arrow_details::status::RunState;
use crate::domain::InferenceConfidence;
use crate::i18n::en::arrow;
use crate::namespace::{bare_namespace, owner_of};

pub use drawn_art::DrawnArt;
pub use hover_content::HoverContent;
pub use reveal_facts::{os_families, RevealFacts};
pub use tile_action::TileAction;
pub use tile_art::TileArt;
pub use tile_input::TileInput;
pub use tile_kind::TileKind;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileModel {
    pub namespace: String,
    pub kind: TileKind,
    pub art: TileArt,
    pub badge: Option<TileBadge>,
    pub caption: String,
    pub hover: Option<HoverContent>,
    pub hover_action: Option<TileAction>,
    pub button: Option<CardButton>,
    pub corner: TileCorner,
    pub stars: Option<u64>,
    pub level: Option<InferenceConfidence>,
    pub icon: Option<String>,
}

/// The mock world's swatch for a namespace (`media.ts`): one of 24 hues, 15 degrees apart, in the range
/// 0..360, plus 360 when the swatch is the lighter of its two lightnesses. `hue % 360` is the hue.
///
/// The arrow, not the identity: `ns@stable` and `ns` get the same art, so an arrow keeps its colour across the
/// sidebar (which lists identities), its tile and its page.
pub fn hue_for(namespace: &str) -> u16 {
    let namespace = crate::namespace::bare_namespace(namespace);
    let mut hash: u32 = 5381;
    for unit in namespace.encode_utf16() {
        hash = hash.wrapping_mul(33) ^ u32::from(unit);
    }
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x7feb_352d);
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x846c_a68b);
    hash ^= hash >> 16;
    let hue = (hash % 24) as u16 * 15;
    hue + if (hash >> 8) % 2 == 1 { 360 } else { 0 }
}

/// Only two actions are worth a hover button, and only because Core can really do them from here:
/// Start/Open on an arrow at rest (execute is hard-gated to `ready`), and Stop on a NeedsAttention
/// (detached) one. Core has no cancel for busy states, so those badges stay informational.
fn hover_action(input: &TileInput) -> Option<TileAction> {
    if input.kind != TileKind::Arrow || !input.user_installed {
        return None;
    }
    match input.state? {
        RunState::Ready => input.start_label.map(|label| TileAction {
            kind: ArrowActionKind::Execute,
            label,
        }),
        RunState::Detached => Some(TileAction {
            kind: ArrowActionKind::Stop,
            label: arrow::ACTION_STOP,
        }),
        _ => None,
    }
}

pub fn build_tile(input: &TileInput) -> TileModel {
    let banner = input.banner.clone().filter(|url| !url.is_empty());
    TileModel {
        namespace: input.namespace.clone(),
        kind: input.kind,
        hover: banner.is_some().then(|| HoverContent {
            title: input.name.clone(),
            tags: input.tags.clone(),
        }),
        art: art(input, banner),
        badge: badge(input),
        caption: input.description.clone(),
        hover_action: hover_action(input),
        button: CardButton::of(input),
        corner: input
            .marks
            .corner(input.page_of.as_deref(), input.host_platform.as_deref()),
        stars: input.marks.stars,
        level: input.marks.level,
        icon: input.icon.clone().filter(|url| !url.is_empty()),
    }
}

fn art(
    input: &TileInput,
    banner: Option<String>,
) -> TileArt {
    let initial = input.name.chars().next();
    let drawn = DrawnArt {
        initial: initial.map_or_else(|| "?".into(), |letter| letter.to_uppercase().collect()),
        icon: input.icon.clone(),
        name: input.name.clone(),
        publisher: owner_of(bare_namespace(&input.namespace)).to_owned(),
        hue: hue_for(&input.namespace),
    };
    match banner {
        Some(url) => TileArt::Banner { url, drawn },
        None => TileArt::Drawn(drawn),
    }
}

fn badge(input: &TileInput) -> Option<TileBadge> {
    if let Some(label) = &input.custom_badge {
        return Some(TileBadge {
            kind: TileBadgeKind::Custom(label.clone()),
            glyph: None,
        });
    }
    badge_for(
        input.state?,
        input.user_installed,
        input.update_ahead,
        input.policy,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::facts::{LifecycleFacts, StepSpec};
    use crate::tile::{BadgePolicy, Extends, Marks};

    fn lifecycle_with_execute() -> LifecycleFacts {
        LifecycleFacts {
            execute: vec![StepSpec {
                step_type: "run".into(),
                ..StepSpec::default()
            }],
            ..LifecycleFacts::default()
        }
    }

    fn installed(state: RunState) -> TileInput {
        TileInput {
            user_installed: true,
            state: Some(state),
            start_label: Some(arrow::ACTION_START),
            description: "PostgreSQL 17.".into(),
            ..TileInput::arrow("github.com/rabbyte/postgres", "PostgreSQL")
        }
    }

    #[test]
    fn the_caption_is_the_description_only() {
        assert_eq!(
            build_tile(&installed(RunState::Ready)).caption,
            "PostgreSQL 17."
        );
    }

    #[test]
    fn a_banner_tile_shows_title_and_tags_on_hover() {
        let input = TileInput {
            banner: Some("https://x/b.png".into()),
            tags: vec!["db".into(), "sql".into()],
            ..installed(RunState::Ready)
        };
        let tile = build_tile(&input);
        assert!(matches!(
            &tile.art,
            TileArt::Banner { url, drawn } if url == "https://x/b.png" && drawn.name == "PostgreSQL"
        ));
        assert_eq!(
            tile.hover,
            Some(HoverContent {
                title: "PostgreSQL".into(),
                tags: vec!["db".into(), "sql".into()]
            })
        );
    }

    #[test]
    fn a_tile_without_a_banner_draws_itself_and_has_no_hover_card() {
        let tile = build_tile(&installed(RunState::Ready));
        let TileArt::Drawn(DrawnArt {
            initial,
            publisher,
            name,
            ..
        }) = tile.art
        else {
            panic!("expected a drawn tile")
        };
        assert_eq!(
            (initial.as_str(), publisher.as_str(), name.as_str()),
            ("P", "rabbyte", "PostgreSQL")
        );
        assert!(tile.hover.is_none());
        let empty = TileInput {
            banner: Some(String::new()),
            ..installed(RunState::Ready)
        };
        assert!(matches!(build_tile(&empty).art, TileArt::Drawn(_)));
    }

    #[test]
    fn the_hue_is_stable_and_in_range() {
        assert_eq!(
            hue_for("github.com/rabbyte/postgres"),
            hue_for("github.com/rabbyte/postgres")
        );
        assert!(hue_for("a") % 360 < 360 && hue_for("b") < 720);
        assert_ne!(hue_for("github.com/a/x"), hue_for("github.com/a/y"));
    }

    #[test]
    fn start_appears_for_a_ready_arrow_that_has_something_to_run() {
        let tile = build_tile(&installed(RunState::Ready));
        assert_eq!(
            tile.hover_action,
            Some(TileAction {
                kind: ArrowActionKind::Execute,
                label: arrow::ACTION_START
            })
        );
        let no_execute =
            installed(RunState::Ready).with_lifecycle(Some(&LifecycleFacts::default()));
        assert_eq!(build_tile(&no_execute).hover_action, None);
    }

    #[test]
    fn open_replaces_start_for_an_arrow_that_launches_its_app() {
        let mut lifecycle = lifecycle_with_execute();
        lifecycle.execute[0].command = Some("${ARROW_APP}".into());
        let input = installed(RunState::Ready).with_lifecycle(Some(&lifecycle));
        assert_eq!(
            build_tile(&input).hover_action.unwrap().label,
            arrow::ACTION_OPEN
        );
    }

    #[test]
    fn only_needs_attention_offers_a_real_stop() {
        let tile = build_tile(&installed(RunState::Detached));
        assert_eq!(
            tile.hover_action,
            Some(TileAction {
                kind: ArrowActionKind::Stop,
                label: arrow::ACTION_STOP
            })
        );
        for state in [
            RunState::Running,
            RunState::Installing,
            RunState::Updating,
            RunState::Stopping,
            RunState::Outdated,
        ] {
            assert_eq!(
                build_tile(&installed(state)).hover_action,
                None,
                "{state:?}"
            );
        }
    }

    #[test]
    fn nothing_on_hover_outside_the_library_or_for_collections() {
        let discovered = TileInput {
            user_installed: false,
            ..installed(RunState::Ready)
        };
        assert_eq!(build_tile(&discovered).hover_action, None);
        let collection = TileInput {
            kind: TileKind::Collection,
            state: None,
            ..installed(RunState::Ready)
        };
        assert_eq!(build_tile(&collection).hover_action, None);
    }

    #[test]
    fn a_custom_badge_wins_over_the_status() {
        let input = TileInput {
            kind: TileKind::Collection,
            state: None,
            custom_badge: Some("12 arrows".into()),
            ..installed(RunState::Running)
        };
        assert_eq!(
            build_tile(&input).badge.unwrap().kind,
            TileBadgeKind::Custom("12 arrows".into())
        );
    }

    #[test]
    fn the_badge_follows_the_policy() {
        let mixed = TileInput {
            policy: BadgePolicy::WithLibraryState,
            ..installed(RunState::Ready)
        };
        assert_eq!(
            build_tile(&mixed).badge.unwrap().kind,
            TileBadgeKind::Installed
        );
        assert!(build_tile(&installed(RunState::Ready)).badge.is_none());
        assert_eq!(
            build_tile(&installed(RunState::Running))
                .badge
                .unwrap()
                .kind,
            TileBadgeKind::Running
        );
    }

    #[test]
    fn a_tile_hands_on_what_its_marks_say() {
        let extends = Extends {
            namespace: "github.com/char2cs/crowbar".into(),
            extension_type: "theme".into(),
        };
        let marks = Marks {
            extends: Some(extends.clone()),
            compatible_os: vec!["linux/amd64".into()],
            stars: Some(57),
            level: Some(InferenceConfidence::High),
            ..Marks::default()
        };
        let platforms = marks.platforms(Some("linux/amd64"));
        for (page_of, corner) in [
            (None, TileCorner::Extension(extends)),
            (
                Some("github.com/char2cs/crowbar".to_owned()),
                TileCorner::Platforms(platforms),
            ),
        ] {
            let tile = build_tile(&TileInput {
                marks: marks.clone(),
                page_of,
                host_platform: Some("linux/amd64".into()),
                ..installed(RunState::Ready)
            });
            assert_eq!(
                (tile.corner, tile.stars, tile.level),
                (corner, Some(57), Some(InferenceConfidence::High))
            );
        }
    }
}
