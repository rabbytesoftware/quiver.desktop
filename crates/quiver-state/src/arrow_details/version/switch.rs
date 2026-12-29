use quiver_core_client::NewRoute;

use super::channel::ChannelFacts;
use super::SwitchAffordance;
use crate::domain::{ArrowDetail, ArrowState, DownloadJob};
use crate::queries::Host;

pub fn is_at_rest(state: ArrowState) -> bool {
    matches!(
        state,
        ArrowState::Absent | ArrowState::Removed | ArrowState::Ready | ArrowState::Outdated
    )
}

pub fn switch_affordance(
    detail: &ArrowDetail,
    host: &Host,
    job: Option<&DownloadJob>,
) -> SwitchAffordance {
    let host_can_switch = [NewRoute::Downloads, NewRoute::Switch]
        .into_iter()
        .all(|route| host.supports(route));
    let has_choice = detail.user_installed && !detail.channels.is_empty();
    if !host_can_switch || !has_choice {
        return SwitchAffordance::Hidden;
    }
    let has_run = detail.active_run.is_some() || detail.beside_run.is_some();
    let is_busy = !is_at_rest(detail.state) || has_run || job.is_some();
    match is_busy {
        true => SwitchAffordance::Disabled,
        false => SwitchAffordance::Enabled,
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
    use std::sync::Arc;

    use super::*;
    use crate::arrow_details::channel::ChannelKind;
    use crate::core_api::{ApiError, FakeCoreApi};
    use crate::domain::{ActiveRun, ArrowChannel, ChannelKind as WireKind};

    fn host() -> Host {
        Host::new(Arc::new(FakeCoreApi::new()), Arc::default())
    }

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
                switch_affordance(&detail(state), &host(), None),
                SwitchAffordance::Enabled
            );
        }
        for state in [S::Running, S::Detached, S::Installing, S::Stopping] {
            assert_eq!(
                switch_affordance(&detail(state), &host(), None),
                SwitchAffordance::Disabled
            );
        }
        let beside = ArrowDetail {
            beside_run: Some(ActiveRun::default()),
            ..detail(S::Ready)
        };
        assert_eq!(
            switch_affordance(&beside, &host(), None),
            SwitchAffordance::Disabled
        );
        assert_eq!(
            switch_affordance(&detail(S::Ready), &host(), Some(&DownloadJob::default())),
            SwitchAffordance::Disabled
        );
    }

    #[tokio::test]
    async fn an_older_host_never_offers_it() {
        for route in [NewRoute::Downloads, NewRoute::Switch] {
            let older = host();
            let refused = async { Err(ApiError::new("404 page not found", 404).into()) };
            let answer: crate::Result<()> = older.ask(route, refused).await;
            assert!(answer.is_err());
            assert_eq!(
                switch_affordance(&detail(ArrowState::Ready), &older, None),
                SwitchAffordance::Hidden
            );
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
        assert_eq!(switch_affordance(&single, &host(), None), hidden);
        let browsed = ArrowDetail {
            user_installed: false,
            ..ready
        };
        assert_eq!(switch_affordance(&browsed, &host(), None), hidden);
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
                .map(|state| switch_affordance(&own(state), &host(), None));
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
