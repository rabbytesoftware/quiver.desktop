use crate::arrow_details::banner::Situation;
use crate::arrow_details::version::channel::newest_beside_the_pin;
use crate::domain::{ArrowDetail, DownloadJob};
use crate::i18n::en::arrow_page::arrow_settings as keys;
use crate::i18n::{Key, Params, Translator};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateStatus {
    pub label: Key,
    pub version: Option<String>,
    pub can_update: bool,
}

fn is_accepted_now(
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> bool {
    let is_free = job.is_none() && detail.beside_run.is_none();
    let situation = Situation::of(detail, job);
    let takes_updates = matches!(
        situation,
        Situation::UpdateAvailable | Situation::OpenWithUpdate | Situation::Running
    );
    is_free && takes_updates
}

impl UpdateStatus {
    pub fn of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
    ) -> Self {
        if detail.has_update() {
            return Self {
                label: keys::UPDATE_AVAILABLE,
                version: None,
                can_update: is_accepted_now(detail, job),
            };
        }
        let version = newest_beside_the_pin(detail);
        Self {
            label: match version {
                Some(_) => keys::VERSION_AVAILABLE,
                None => keys::UP_TO_DATE,
            },
            version,
            can_update: false,
        }
    }

    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        let version = self.version.clone().unwrap_or_default();
        tr.t_with(self.label, &Params::new().with("version", version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, job, run, with_update, GAME};
    use crate::domain::{ArrowChannel, ArrowState as S, ChannelKind, DownloadStage, DownloadVerb};

    fn newer(can_update: bool) -> UpdateStatus {
        UpdateStatus {
            label: keys::UPDATE_AVAILABLE,
            version: None,
            can_update,
        }
    }

    #[test]
    fn an_update_is_offered_in_every_state_core_accepts_it_in() {
        for (state, can_update) in [
            (S::Absent, false),
            (S::Installing, false),
            (S::Updating, false),
            (S::Ready, true),
            (S::Running, true),
            (S::Stopping, false),
            (S::Draining, false),
            (S::Detached, false),
            (S::Uninstalling, false),
            (S::Removed, false),
            (S::Outdated, true),
        ] {
            assert_eq!(
                UpdateStatus::of(&with_update(state), None),
                newer(can_update),
                "{state:?}"
            );
            if state == S::Outdated {
                continue;
            }
            let current = UpdateStatus {
                label: keys::UP_TO_DATE,
                version: None,
                can_update: false,
            };
            assert_eq!(UpdateStatus::of(&game(state), None), current, "{state:?}");
        }
    }

    #[test]
    fn an_update_is_offered_beside_a_run_but_not_beside_a_method() {
        for state in [S::Ready, S::Running, S::Outdated] {
            for (active, side, can_update) in [
                (Some("_execute"), None, state == S::Running),
                (Some("wipe"), None, false),
                (Some("_execute"), Some("backup"), false),
                (None, Some("backup"), false),
            ] {
                let detail = ArrowDetail {
                    active_run: active.map(run),
                    beside_run: side.map(run),
                    ..with_update(state)
                };
                let status = UpdateStatus::of(&detail, None);
                assert_eq!(status, newer(can_update), "{state:?} {active:?} {side:?}");
            }
        }
    }

    #[test]
    fn an_update_is_not_offered_while_a_job_of_the_arrow_waits_or_runs() {
        use DownloadStage::{Done, Downloading, Failed, Installing, Paused, Waiting};
        for (stage, can_update) in [
            (Waiting, false),
            (Downloading, false),
            (Installing, false),
            (Done, true),
            (Failed, true),
            (Paused, false),
        ] {
            for verb in [DownloadVerb::Update, DownloadVerb::Switch] {
                for state in [S::Ready, S::Running, S::Outdated] {
                    let downloads = job(verb, stage, None);
                    let status = UpdateStatus::of(&with_update(state), downloads.active_job(GAME));
                    assert_eq!(status, newer(can_update), "{stage:?} {verb:?} {state:?}");
                }
            }
        }
    }

    #[test]
    fn a_pin_names_the_newer_version_and_is_offered_no_update() {
        let held = |selector: &str| ArrowDetail {
            selector: selector.into(),
            resolved_ref: selector.into(),
            channels: vec![ArrowChannel {
                name: "stable".into(),
                kind: ChannelKind::Ordered,
                latest: "v2".into(),
                count: None,
                members: Some(vec!["v2".into(), "v1".into()]),
            }],
            ..game(S::Ready)
        };
        let told = |detail: &ArrowDetail| {
            let status = UpdateStatus::of(detail, None);
            (status.text(&Translator::default()), status.can_update)
        };
        assert_eq!(told(&held("v1")), ("v2 available".into(), false));
        assert_eq!(told(&held("v2")), ("Up to date".into(), false));
        let behind = ArrowDetail {
            channels: held("v1").channels,
            selector: "v1".into(),
            ..with_update(S::Ready)
        };
        assert_eq!(told(&behind), ("Update available".into(), true));
    }
}
