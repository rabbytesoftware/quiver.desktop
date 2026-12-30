use super::channel::ChannelFacts;
use super::SwitchAffordance;
use crate::domain::{ArrowDetail, ArrowState, DownloadJob};

pub fn is_at_rest(state: ArrowState) -> bool {
    matches!(
        state,
        ArrowState::Absent | ArrowState::Removed | ArrowState::Ready | ArrowState::Outdated
    )
}

pub fn switch_affordance(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> SwitchAffordance {
    let has_choice = detail.user_installed && !detail.channels.is_empty();
    if !has_choice {
        return SwitchAffordance::Hidden;
    }
    let has_run = detail.active_run.is_some() || detail.beside_run.is_some();
    let is_free = detail.is_only_open() || (is_at_rest(detail.state) && !has_run);
    match is_free && job.is_none() {
        true => SwitchAffordance::Enabled,
        false => SwitchAffordance::Disabled,
    }
}

pub fn is_older(
    channels: &[ChannelFacts],
    picked: &str,
    installed: &str,
) -> bool {
    channels
        .iter()
        .filter_map(|channel| {
            let place = |version: &str| channel.members.iter().position(|m| m == version);
            Some(place(picked)? > place(installed)?)
        })
        .any(|older| older)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::opened_by_hand;
    use crate::arrow_details::channel::ChannelKind;
    use crate::domain::{ActiveRun, ArrowChannel, ChannelKind as WireKind};

    fn detail(state: ArrowState) -> ArrowDetail {
        ArrowDetail {
            namespace: "github.com/acme/game@stable".into(),
            user_installed: true,
            state,
            channels: vec![ArrowChannel {
                name: "stable".into(),
                kind: WireKind::Ordered,
                latest: "v2".into(),
                count: None,
                members: None,
            }],
            ..ArrowDetail::default()
        }
    }

    #[test]
    fn only_an_arrow_at_rest_can_switch() {
        use ArrowState as S;
        for state in [S::Absent, S::Removed, S::Ready, S::Outdated] {
            assert_eq!(
                switch_affordance(&detail(state), None),
                SwitchAffordance::Enabled
            );
        }
        for state in [S::Running, S::Detached, S::Installing, S::Stopping] {
            assert_eq!(
                switch_affordance(&detail(state), None),
                SwitchAffordance::Disabled
            );
        }
        let beside = ArrowDetail {
            beside_run: Some(ActiveRun::default()),
            ..detail(S::Ready)
        };
        assert_eq!(switch_affordance(&beside, None), SwitchAffordance::Disabled);
        assert_eq!(
            switch_affordance(&detail(S::Ready), Some(&DownloadJob::default())),
            SwitchAffordance::Disabled
        );
    }

    #[test]
    fn an_app_opened_by_hand_can_be_switched_as_at_rest() {
        use ArrowState as S;
        use SwitchAffordance::{Disabled, Enabled};
        for (state, job, expected) in [
            (S::Running, None, Enabled),
            (S::Running, Some(DownloadJob::default()), Disabled),
            (S::Stopping, None, Disabled),
        ] {
            let opened = ArrowDetail {
                active_run: Some(opened_by_hand()),
                ..detail(state)
            };
            let found = switch_affordance(&opened, job.as_ref());
            assert_eq!(found, expected, "{state:?}");
        }
    }

    #[test]
    fn it_is_hidden_where_there_is_nothing_to_switch() {
        let ready = detail(ArrowState::Ready);
        let hidden = SwitchAffordance::Hidden;
        let single = ArrowDetail {
            channels: vec![],
            ..ready.clone()
        };
        assert_eq!(switch_affordance(&single, None), hidden);
        let browsed = ArrowDetail {
            user_installed: false,
            ..ready
        };
        assert_eq!(switch_affordance(&browsed, None), hidden);
    }

    #[test]
    fn quiver_s_own_two_arrows_switch_like_any_other() {
        for namespace in [
            "github.com/rabbytesoftware/quiver.desktop@stable",
            "github.com/rabbytesoftware/quiver.core@stable",
        ] {
            let own = |state| ArrowDetail {
                namespace: namespace.into(),
                ..detail(state)
            };
            let offered = [ArrowState::Ready, ArrowState::Updating]
                .map(|state| switch_affordance(&own(state), None));
            let wanted = [SwitchAffordance::Enabled, SwitchAffordance::Disabled];
            assert_eq!(offered, wanted, "{namespace}");
        }
    }

    #[test]
    fn a_version_further_down_the_list_is_older() {
        let channels = [ChannelFacts {
            name: "stable".into(),
            kind: ChannelKind::Ordered,
            latest: "v3".into(),
            members: vec!["v3".into(), "v2".into(), "v1".into()],
        }];
        assert!(is_older(&channels, "v1", "v2"));
        assert!(!is_older(&channels, "v3", "v2"));
        assert!(!is_older(&channels, "v2", "v2"));
        assert!(!is_older(&channels, "nightly", "v2"));
    }
}
