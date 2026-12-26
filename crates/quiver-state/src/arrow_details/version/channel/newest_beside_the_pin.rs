use super::{default_version, ChannelSelection};
use crate::domain::{ArrowDetail, SelectorKind};

pub fn newest_beside_the_pin(detail: &ArrowDetail) -> Option<String> {
    let is_held = detail.selector_kind == SelectorKind::Pin && detail.state.is_installed();
    if !is_held {
        return None;
    }
    let held = ChannelSelection::of(detail);
    let newest = default_version(held.selected_channel_entry()?);
    (newest != detail.selector).then_some(newest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowChannel, ArrowState, ChannelKind};

    fn channel(
        name: &str,
        members: &[&str],
    ) -> ArrowChannel {
        ArrowChannel {
            name: name.into(),
            kind: ChannelKind::Ordered,
            latest: members[0].into(),
            count: None,
            members: Some(members.iter().map(|member| (*member).into()).collect()),
        }
    }

    fn held_at(selector: &str) -> ArrowDetail {
        ArrowDetail {
            selector: selector.into(),
            selector_kind: SelectorKind::Pin,
            resolved_ref: selector.into(),
            state: ArrowState::Ready,
            channels: vec![
                channel("beta", &["v4-beta", "v3-beta"]),
                channel("stable", &["v3", "v2", "v1"]),
            ],
            ..ArrowDetail::default()
        }
    }

    #[test]
    fn a_pin_hears_of_the_newest_version_of_the_channel_that_holds_it() {
        for (selector, newest) in [
            ("v1", Some("v3")),
            ("v2", Some("v3")),
            ("v3", None),
            ("v3-beta", Some("v4-beta")),
            ("v4-beta", None),
            ("main", None),
        ] {
            let found = newest_beside_the_pin(&held_at(selector));
            assert_eq!(found.as_deref(), newest, "{selector}");
        }
    }

    #[test]
    fn nothing_is_newer_for_what_is_no_pin_not_installed_or_without_channels() {
        let of_kind = |selector_kind| ArrowDetail {
            selector_kind,
            ..held_at("v1")
        };
        let kinds = [
            SelectorKind::Channel,
            SelectorKind::Constraint,
            SelectorKind::Commit,
        ];
        let absent = ArrowDetail {
            state: ArrowState::Absent,
            ..held_at("v1")
        };
        let unread = ArrowDetail {
            channels: vec![],
            ..held_at("v1")
        };
        let others = kinds.map(of_kind).into_iter().chain([absent, unread]);
        for detail in others {
            assert_eq!(newest_beside_the_pin(&detail), None, "{detail:?}");
        }
    }
}
