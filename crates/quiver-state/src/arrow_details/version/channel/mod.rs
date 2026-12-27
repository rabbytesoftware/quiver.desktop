mod channel_facts;
mod channel_kind;
mod channel_selection;
mod installed_release;
mod newest_beside_the_pin;

use installed_release::InstalledRelease;

pub use channel_facts::ChannelFacts;
pub use channel_kind::ChannelKind;
pub use channel_selection::ChannelSelection;
pub use newest_beside_the_pin::newest_beside_the_pin;

fn default_version(channel: &ChannelFacts) -> String {
    match channel.kind {
        ChannelKind::Ordered => channel.members.first().unwrap_or(&channel.latest).clone(),
        ChannelKind::Pointer => channel.latest.clone(),
    }
}

pub fn selector_for(
    channel: Option<&ChannelFacts>,
    version: Option<&str>,
) -> Option<String> {
    let channel = channel?;
    match version {
        None => Some(channel.name.clone()),
        Some(v) if v == default_version(channel) => Some(channel.name.clone()),
        Some(v) => Some(v.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{self, ArrowChannel, ArrowDetail};

    #[test]
    fn a_selection_follows_the_channel_and_the_versions_of_the_detail() {
        let channel = |name: &str, kind, members: Option<Vec<String>>| ArrowChannel {
            name: name.into(),
            kind,
            latest: "v2".into(),
            count: None,
            members,
        };
        let detail = ArrowDetail {
            selector: "v1".into(),
            channels: vec![
                channel(
                    "stable",
                    domain::ChannelKind::Ordered,
                    Some(vec!["v2".into(), "v1".into()]),
                ),
                channel("nightly", domain::ChannelKind::Pointer, None),
            ],
            ..ArrowDetail::default()
        };
        let facts = |name: &str, kind, members: &[&str]| ChannelFacts {
            name: name.into(),
            kind,
            latest: "v2".into(),
            members: members.iter().map(|member| (*member).into()).collect(),
        };
        let expected = vec![
            facts("stable", ChannelKind::Ordered, &["v2", "v1"]),
            facts("nightly", ChannelKind::Pointer, &[]),
        ];
        assert_eq!(
            ChannelSelection::of(&detail),
            ChannelSelection::seed("v1", expected)
        );
    }

    fn installed(
        selector: &str,
        version: &str,
    ) -> ArrowDetail {
        let of = |name: &str, kind, latest: &str, members: &[&str]| ArrowChannel {
            name: name.into(),
            kind,
            latest: latest.into(),
            count: None,
            members: Some(members.iter().map(|member| (*member).into()).collect()),
        };
        let ordered = domain::ChannelKind::Ordered;
        let pointer = domain::ChannelKind::Pointer;
        ArrowDetail {
            selector: selector.into(),
            resolved_ref: version.into(),
            state: domain::ArrowState::Ready,
            channels: vec![
                of("stable", ordered, "v2", &["v2", "v1"]),
                of("beta", ordered, "v3-beta", &["v3-beta"]),
                of("nightly", pointer, "nightly-latest", &[]),
            ],
            ..ArrowDetail::default()
        }
    }

    #[test]
    fn an_installed_release_no_channel_lists_is_named_and_can_be_kept() {
        for (selector, version, shown, versions) in [
            (
                "beta",
                "v4-beta",
                Some("v4-beta"),
                vec!["v4-beta", "v3-beta"],
            ),
            ("beta", "v3-beta", Some("v3-beta"), vec!["v3-beta"]),
            ("stable", "v1", Some("v2"), vec!["v2", "v1"]),
            ("stable", "", Some("v2"), vec!["v2", "v1"]),
            ("v1", "v1", Some("v1"), vec!["v2", "v1"]),
            ("v0", "v0", Some("v0"), vec![]),
            ("v1.*", "v1.9", Some("v1.9"), vec![]),
            ("nightly", "nightly-latest", Some("nightly-latest"), vec![]),
        ] {
            let picked = ChannelSelection::of(&installed(selector, version));
            let seen = (picked.selected_version(), picked.versions());
            assert_eq!(seen, (shown, versions), "{selector} {version}");
            let follows = picked.selected_channel().map(|_| selector.to_owned());
            assert_eq!(picked.selector(), follows, "{selector} {version}");
        }
        let absent = ArrowDetail {
            state: domain::ArrowState::Absent,
            ..installed("beta", "v4-beta")
        };
        let picked = ChannelSelection::of(&absent);
        assert_eq!(picked.selected_version(), Some("v3-beta"));
    }

    #[test]
    fn the_unlisted_release_belongs_to_the_channel_that_is_followed() {
        let mut picked = ChannelSelection::of(&installed("beta", "v4-beta"));
        picked.select_channel("stable");
        let stable = (picked.selected_version(), picked.selector());
        assert_eq!(stable, (Some("v2"), Some("stable".into())));
        picked.select_channel("beta");
        let beta = (picked.selected_version(), picked.selector());
        assert_eq!(beta, (Some("v4-beta"), Some("beta".into())));
    }

    fn stable() -> ChannelFacts {
        ChannelFacts {
            name: "stable".into(),
            kind: ChannelKind::Ordered,
            latest: "v2".into(),
            members: vec!["v2".into(), "v1".into()],
        }
    }

    fn nightly() -> ChannelFacts {
        ChannelFacts {
            name: "nightly".into(),
            kind: ChannelKind::Pointer,
            latest: "nightly-latest".into(),
            members: vec![],
        }
    }

    fn beta() -> ChannelFacts {
        ChannelFacts {
            name: "beta".into(),
            kind: ChannelKind::Ordered,
            latest: "v3-beta".into(),
            members: vec!["v3-beta".into()],
        }
    }

    #[test]
    fn the_channels_newest_follows_the_channel_and_older_versions_pin() {
        assert_eq!(
            selector_for(Some(&stable()), Some("v2")).as_deref(),
            Some("stable")
        );
        assert_eq!(
            selector_for(Some(&stable()), Some("v1")).as_deref(),
            Some("v1")
        );
    }

    #[test]
    fn a_pointer_follows_when_its_own_ref_is_kept_and_pins_anything_typed() {
        assert_eq!(
            selector_for(Some(&nightly()), Some("nightly-latest")).as_deref(),
            Some("nightly")
        );
        assert_eq!(
            selector_for(Some(&nightly()), Some("a1b2c3d")).as_deref(),
            Some("a1b2c3d")
        );
    }

    #[test]
    fn no_version_follows_the_channel_and_no_channel_says_nothing() {
        assert_eq!(
            selector_for(Some(&stable()), None).as_deref(),
            Some("stable")
        );
        assert_eq!(selector_for(None, Some("v1")), None);
    }

    #[test]
    fn seeds_from_the_channel_the_identity_follows() {
        let sel = ChannelSelection::seed("beta", vec![stable(), beta()]);
        assert_eq!(sel.selected_channel(), Some("beta"));
        assert_eq!(sel.selected_version(), Some("v3-beta"));
        assert_eq!(sel.selector().as_deref(), Some("beta"));
    }

    #[test]
    fn seeds_a_pinned_identity_onto_the_channel_that_lists_it() {
        let sel = ChannelSelection::seed("v1", vec![stable(), beta()]);
        assert_eq!(sel.selected_channel(), Some("stable"));
        assert_eq!(sel.selected_version(), Some("v1"));
        assert_eq!(sel.selector().as_deref(), Some("v1"));
    }

    #[test]
    fn a_selector_no_channel_lists_picks_nothing_until_channels_arrive() {
        let sel = ChannelSelection::seed("stable", vec![]);
        assert_eq!(sel.selector(), None);
        let sel = ChannelSelection::seed("v9.*", vec![stable()]);
        assert_eq!(sel.selected_channel(), None);
        assert_eq!(sel.selector(), None);
        assert_eq!(
            ChannelSelection::seed("stable", vec![stable()]).selected_channel(),
            Some("stable")
        );
    }

    #[test]
    fn picking_a_channel_resets_to_its_newest_and_a_version_pins() {
        let mut sel = ChannelSelection::seed("v1", vec![stable(), beta()]);
        sel.select_channel("beta");
        assert_eq!(sel.selected_version(), Some("v3-beta"));
        assert_eq!(sel.selector().as_deref(), Some("beta"));
        sel.select_channel("stable");
        sel.select_version("v1");
        assert_eq!(sel.selector().as_deref(), Some("v1"));
    }
}
