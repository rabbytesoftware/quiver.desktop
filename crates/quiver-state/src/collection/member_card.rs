use crate::arrow_details::inference::auto_made;
use crate::domain::{collection_arrow_route, ArrowEntry, ArrowState, CollectionArrow};
use crate::library::rows::row_named;
use crate::namespace::{bare_namespace, name_in};
use crate::tile::{BadgePolicy, Marks, TileInput};

#[derive(Clone, Debug, PartialEq)]
pub enum MemberCard {
    Arrow(Box<TileInput>),
    Unresolved { route: String, name: String },
}

pub fn member_cards(
    members: &[CollectionArrow],
    library: &[ArrowEntry],
) -> Vec<MemberCard> {
    members
        .iter()
        .map(|member| MemberCard::of(member, library))
        .collect()
}

impl MemberCard {
    fn of(
        member: &CollectionArrow,
        library: &[ArrowEntry],
    ) -> Self {
        let route = collection_arrow_route(member);
        let name = name_of(member);
        if !member.resolved {
            return Self::Unresolved { route, name };
        }
        let bare = bare_namespace(&member.namespace);
        let row = row_named(library, &route).or_else(|| row_named(library, bare));
        let card = match row {
            Some(row) => TileInput::from_arrow_entry(row),
            None => not_held(member, &route, &name),
        };
        Self::Arrow(Box::new(TileInput {
            policy: BadgePolicy::WithLibraryState,
            ..card
        }))
    }
}

fn name_of(member: &CollectionArrow) -> String {
    match member.name.as_deref() {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => name_in(&member.namespace).to_owned(),
    }
}

fn not_held(
    member: &CollectionArrow,
    route: &str,
    name: &str,
) -> TileInput {
    TileInput {
        version: member.version.clone().unwrap_or_default(),
        description: member.description.clone().unwrap_or_default(),
        icon: member.icon.clone(),
        banner: member.banner.clone(),
        state: Some(ArrowState::Absent),
        marks: Marks {
            extends: member.extends.clone(),
            auto_made: auto_made(member.origin, member.host_confidence, member.confidence),
            ..Marks::default()
        },
        ..TileInput::arrow(route, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowOrigin, AutoMade, Extends, InferenceConfidence};
    use crate::downloads::HostDownloads;
    use crate::library::fixtures::entry;
    use crate::tile::{build_tile, CardButton, TileBadgeKind};

    fn member(
        namespace: &str,
        version: Option<&str>,
        name: Option<&str>,
    ) -> CollectionArrow {
        CollectionArrow {
            namespace: namespace.into(),
            version: version.map(Into::into),
            resolved: true,
            name: name.map(Into::into),
            ..CollectionArrow::default()
        }
    }

    fn shown(
        member: &CollectionArrow,
        library: &[ArrowEntry],
    ) -> (String, String, TileBadgeKind, Option<CardButton>) {
        let MemberCard::Arrow(card) = MemberCard::of(member, library) else {
            panic!("a member that resolved has a card");
        };
        let tile = build_tile(&card.with_downloads(&HostDownloads::default(), str::to_owned));
        let badge = tile.badge.map(|badge| badge.kind);
        (tile.namespace, tile.version, badge.unwrap(), tile.button)
    }

    #[test]
    fn a_member_you_have_shows_and_starts_the_version_you_have() {
        let library = [
            entry("github.com/x/a@v1", "A"),
            ArrowEntry {
                state: ArrowState::Installing,
                ..entry("github.com/x/b@v1", "B")
            },
        ];
        let cases = [
            (
                "github.com/x/a",
                Some("v2"),
                (
                    "github.com/x/a@v1",
                    "v1",
                    TileBadgeKind::Installed,
                    Some(CardButton::Start),
                ),
            ),
            (
                "github.com/x/b",
                None,
                ("github.com/x/b@v1", "v1", TileBadgeKind::Installing, None),
            ),
            (
                "github.com/x/c",
                Some("v2"),
                (
                    "github.com/x/c@v2",
                    "v2",
                    TileBadgeKind::NotInstalled,
                    Some(CardButton::Get),
                ),
            ),
        ];
        for (namespace, version, (acts_on, says, badge, button)) in cases {
            let seen = shown(&member(namespace, version, None), &library);
            assert_eq!(seen, (acts_on.into(), says.into(), badge, button));
        }
    }

    #[test]
    fn a_member_outside_the_library_has_the_mark_its_origin_gives_it() {
        use InferenceConfidence::{High, Medium};
        let (inferred, declared) = (Some(ArrowOrigin::Inferred), Some(ArrowOrigin::Declared));
        let made = |level| Some(AutoMade { level });
        for (origin, here, overall, expected) in [
            (inferred, Some(High), Some(Medium), made(Some(High))),
            (inferred, None, Some(Medium), made(Some(Medium))),
            (inferred, None, None, made(None)),
            (declared, None, None, None),
            (None, None, None, None),
        ] {
            let found = CollectionArrow {
                origin,
                host_confidence: here,
                confidence: overall,
                ..member("github.com/x/found", None, None)
            };
            let marks = not_held(&found, "github.com/x/found", "found").marks;
            let expected = Marks {
                auto_made: expected,
                ..Marks::default()
            };
            assert_eq!(marks, expected, "{origin:?} {here:?} {overall:?}");
        }
    }

    #[test]
    fn a_member_outside_the_library_has_the_mark_of_an_extension() {
        let extends = Some(Extends {
            namespace: "github.com/x/app".into(),
            extension_type: "theme".into(),
        });
        let found = CollectionArrow {
            extends: extends.clone(),
            ..member("github.com/x/found", None, None)
        };
        let marks = not_held(&found, "github.com/x/found", "found").marks;
        let expected = Marks {
            extends,
            ..Marks::default()
        };
        assert_eq!(marks, expected);
    }

    #[test]
    fn a_member_that_did_not_resolve_keeps_its_place_under_its_own_name() {
        let gone = CollectionArrow {
            resolved: false,
            ..member("github.com/x/gone", None, Some(""))
        };
        let named = member("github.com/x/ark", None, Some("Ark"));
        let cards = member_cards(&[gone, named], &[]);
        let expected = MemberCard::Unresolved {
            route: "github.com/x/gone".into(),
            name: "gone".into(),
        };
        assert_eq!(cards[0], expected);
        assert!(matches!(&cards[1], MemberCard::Arrow(card) if card.name == "Ark"));
    }
}
