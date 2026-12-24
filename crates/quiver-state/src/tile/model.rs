mod carrying;
mod drawn_art;
mod target;
mod tile_art;
mod tile_input;
mod tile_kind;

use super::badge::{badge_for, TileBadge, TileBadgeKind};
use super::{CardButton, TileCorner};
use crate::arrow_details::{RunState, StatusGlyph};
use crate::domain::InferenceConfidence;
use crate::namespace::{bare_namespace, owner_of};

pub use drawn_art::DrawnArt;
pub use tile_art::TileArt;
pub use tile_input::TileInput;
pub use tile_kind::TileKind;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileModel {
    pub namespace: String,
    pub target: String,
    pub kind: TileKind,
    pub art: TileArt,
    pub badge: Option<TileBadge>,
    pub caption: String,
    pub version: String,
    pub button: Option<CardButton>,
    pub corner: TileCorner,
    pub stars: Option<u64>,
    pub level: Option<InferenceConfidence>,
    pub icon: Option<String>,
}

pub fn hue_for(namespace: &str) -> u16 {
    let namespace = bare_namespace(namespace);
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

pub fn build_tile(input: &TileInput) -> TileModel {
    TileModel {
        namespace: input.namespace.clone(),
        target: input.target(),
        kind: input.kind,
        art: art(input),
        badge: badge(input),
        caption: input.description.clone(),
        version: input.version.clone(),
        button: CardButton::of(input),
        corner: input
            .marks
            .corner(input.page_of.as_deref(), input.host_platform.as_deref()),
        stars: input.marks.stars,
        level: input.marks.level,
        icon: input.icon.clone().filter(|url| !url.is_empty()),
    }
}

fn art(input: &TileInput) -> TileArt {
    let initial = input.name.chars().next();
    let drawn = DrawnArt {
        initial: initial.map_or_else(|| "?".into(), |letter| letter.to_uppercase().collect()),
        icon: input.icon.clone(),
        name: input.name.clone(),
        publisher: publisher(input),
        hue: hue_for(&input.namespace),
    };
    match input.banner.clone().filter(|url| !url.is_empty()) {
        Some(url) => TileArt::Banner { url, drawn },
        None => TileArt::Drawn(drawn),
    }
}

fn publisher(input: &TileInput) -> Option<String> {
    let is_extension = input.marks.extends.is_some();
    (!is_extension).then(|| owner_of(bare_namespace(&input.namespace)).to_owned())
}

fn badge(input: &TileInput) -> Option<TileBadge> {
    if let Some(label) = &input.custom_badge {
        return Some(TileBadge {
            kind: TileBadgeKind::Custom(label.clone()),
            glyph: None,
        });
    }
    let state = input.state?;
    if let Some(job) = input.job.filter(|_| is_at_rest(input, state)) {
        return Some(TileBadge {
            kind: TileBadgeKind::Job(job),
            glyph: job.has_started().then_some(StatusGlyph::Busy),
        });
    }
    badge_for(
        state,
        input.user_installed,
        input.update_ahead,
        input.policy,
    )
}

fn is_at_rest(
    input: &TileInput,
    state: RunState,
) -> bool {
    !input.user_installed
        || matches!(
            state,
            RunState::Absent | RunState::Removed | RunState::Ready | RunState::Outdated
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadVerb, Extends};
    use crate::downloads::{CardJob, CardStage};
    use crate::tile::{BadgePolicy, Marks};

    fn installed(state: RunState) -> TileInput {
        TileInput {
            user_installed: true,
            state: Some(state),
            can_start: true,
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
    fn a_banner_tile_shows_its_banner() {
        let input = TileInput {
            banner: Some("https://x/b.png".into()),
            ..installed(RunState::Ready)
        };
        let tile = build_tile(&input);
        assert!(matches!(
            &tile.art,
            TileArt::Banner { url, drawn } if url == "https://x/b.png" && drawn.name == "PostgreSQL"
        ));
    }

    #[test]
    fn a_tile_without_a_banner_draws_itself() {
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
            (initial.as_str(), publisher.as_deref(), name.as_str()),
            ("P", Some("rabbyte"), "PostgreSQL")
        );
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
    fn an_arrow_at_rest_shows_its_job_and_one_that_runs_shows_that() {
        let job = |stage| CardJob {
            stage,
            verb: DownloadVerb::Update,
        };
        let badge = |state, stage| {
            build_tile(&TileInput {
                job: Some(job(stage)),
                ..installed(state)
            })
            .badge
        };
        let shown = |stage, glyph| {
            Some(TileBadge {
                kind: TileBadgeKind::Job(job(stage)),
                glyph,
            })
        };
        for state in [
            RunState::Absent,
            RunState::Removed,
            RunState::Ready,
            RunState::Outdated,
        ] {
            for (stage, glyph) in [
                (CardStage::Waiting, None),
                (CardStage::Installing, Some(StatusGlyph::Busy)),
            ] {
                assert_eq!(badge(state, stage), shown(stage, glyph), "{state:?}");
            }
        }
        for state in [RunState::Running, RunState::Detached, RunState::Updating] {
            let alone = build_tile(&installed(state)).badge;
            assert_eq!(badge(state, CardStage::Waiting), alone, "{state:?}");
        }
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
