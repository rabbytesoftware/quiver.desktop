use crate::arrow_details::banner::{
    job_block, main_action, run_block, Action, ProgressBlock, Situation,
};
use crate::domain::{is_quiver_own_component, ArrowDetail, ArrowEntry, DownloadJob};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;
use crate::library::ListedArrow;
use crate::namespace::at_version;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Featured {
    pub namespace: String,
    pub main: Option<Action>,
    pub beside: Option<Action>,
    pub block: Option<ProgressBlock>,
}

impl Featured {
    pub fn of(
        listed: &ListedArrow,
        downloads: &HostDownloads,
        translator: &Translator,
    ) -> Self {
        let Some(row) = &listed.row else {
            let version = listed.found.versions.last().map_or("", String::as_str);
            let absent = ArrowDetail {
                namespace: listed.found.namespace.clone(),
                ..ArrowDetail::default()
            };
            return Self {
                namespace: at_version(&listed.found.namespace, version),
                ..Self::from_detail(&absent, true, downloads, translator)
            };
        };
        Self::from_detail(&detail_of(row), row.can_start(), downloads, translator)
    }

    fn from_detail(
        detail: &ArrowDetail,
        can_start: bool,
        downloads: &HostDownloads,
        translator: &Translator,
    ) -> Self {
        let namespace = detail.namespace.clone();
        let job = downloads.active_job(&namespace);
        let situation = Situation::of(detail, job);
        let is_own = is_quiver_own_component(&namespace);
        let can_run = can_start && !is_own;
        let main = main_action(situation, job.or(downloads.failed_job(&namespace)));
        Self {
            main: main.and_then(|action| offered(action, is_own, can_run)),
            beside: beside(situation, detail, job)
                .and_then(|action| offered(action, is_own, can_run)),
            block: block(situation, detail, job, downloads, translator),
            namespace,
        }
    }
}

fn detail_of(row: &ArrowEntry) -> ArrowDetail {
    ArrowDetail {
        namespace: row.namespace.clone(),
        state: row.state,
        user_installed: true,
        active_run: row.active_run.clone(),
        side_run: row.side_run.clone(),
        ..ArrowDetail::default()
    }
}

fn offered(
    action: Action,
    is_own: bool,
    can_run: bool,
) -> Option<Action> {
    match action {
        Action::Reinstall if is_own => Some(Action::Install),
        Action::Start | Action::Restart | Action::Stop => can_run.then_some(action),
        Action::AddToLibrary => (!is_own).then_some(action),
        _ => Some(action),
    }
}

fn beside(
    situation: Situation,
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
) -> Option<Action> {
    match situation {
        Situation::NotInstalled if !detail.user_installed && job.is_none() => {
            Some(Action::AddToLibrary)
        }
        Situation::UpdateAvailable => Some(Action::Start),
        Situation::Running => Some(Action::Restart),
        _ => None,
    }
}

fn block(
    situation: Situation,
    detail: &ArrowDetail,
    job: Option<&DownloadJob>,
    downloads: &HostDownloads,
    translator: &Translator,
) -> Option<ProgressBlock> {
    let run = detail.active_run.as_ref();
    match (situation, job) {
        (Situation::MethodBeside, _) => {
            let beside = detail.side_run.as_ref();
            Some(run_block(beside, detail.state, translator))
        }
        (_, Some(job)) => Some(job_block(job, downloads, run, translator)),
        (Situation::Working, None) => Some(run_block(run, detail.state, translator)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowState, DownloadQueue, DownloadStage, DownloadVerb, SearchEntry};
    use crate::library::fixtures::plain;
    use crate::search::relevance::fixtures::entry as found;

    const APP: &str = "github.com/a/app";
    const OWN: &str = "github.com/rabbytesoftware/quiver.core";

    fn listed(
        namespace: &str,
        state: Option<ArrowState>,
    ) -> ListedArrow {
        let found = SearchEntry {
            versions: vec!["v1".into(), "v2".into()],
            ..found(namespace, "App")
        };
        let row = state.map(|state| ArrowEntry {
            state,
            ..plain(&format!("{namespace}@stable"))
        });
        ListedArrow { found, row }
    }

    fn shown(
        listed: &ListedArrow,
        downloads: &HostDownloads,
    ) -> Featured {
        Featured::of(listed, downloads, &Translator::default())
    }

    #[test]
    fn the_large_card_offers_what_can_be_done_now() {
        use Action::{AddToLibrary, Install, Reinstall, Restart, Start, Stop, Update};
        for (namespace, state, main, beside) in [
            (APP, None, Some(Install), Some(AddToLibrary)),
            (APP, Some(ArrowState::Absent), Some(Install), None),
            (APP, Some(ArrowState::Ready), Some(Start), None),
            (APP, Some(ArrowState::Outdated), Some(Update), Some(Start)),
            (APP, Some(ArrowState::Running), Some(Stop), Some(Restart)),
            (APP, Some(ArrowState::Detached), Some(Stop), None),
            (APP, Some(ArrowState::Removed), Some(Reinstall), None),
            (APP, Some(ArrowState::Updating), None, None),
            (OWN, None, Some(Install), None),
            (OWN, Some(ArrowState::Removed), Some(Install), None),
            (OWN, Some(ArrowState::Ready), None, None),
            (OWN, Some(ArrowState::Outdated), Some(Update), None),
            (OWN, Some(ArrowState::Running), None, None),
        ] {
            let featured = shown(&listed(namespace, state), &HostDownloads::default());
            assert_eq!(
                (featured.main, featured.beside),
                (main, beside),
                "{namespace} {state:?}"
            );
        }
    }

    #[test]
    fn nothing_starts_what_has_nothing_to_execute() {
        use Action::Update;
        for (state, main) in [
            (ArrowState::Ready, None),
            (ArrowState::Outdated, Some(Update)),
        ] {
            let mut package = listed(APP, Some(state));
            if let Some(row) = &mut package.row {
                row.startable = Some(false);
            }
            let featured = shown(&package, &HostDownloads::default());
            assert_eq!((featured.main, featured.beside), (main, None));
        }
    }

    #[test]
    fn it_names_the_version_it_acts_on() {
        for (state, namespace) in [
            (None, "github.com/a/app@v2"),
            (Some(ArrowState::Ready), "github.com/a/app@stable"),
        ] {
            let featured = shown(&listed(APP, state), &HostDownloads::default());
            assert_eq!(featured.namespace, namespace);
        }
    }

    #[test]
    fn a_download_and_a_step_take_the_place_of_the_button() {
        let job = DownloadJob {
            id: "job".into(),
            namespace: APP.into(),
            verb: DownloadVerb::Install,
            stage: DownloadStage::Queued,
            position: Some(0),
            ..DownloadJob::default()
        };
        let downloads = HostDownloads {
            queue: DownloadQueue {
                jobs: vec![job],
                ..DownloadQueue::default()
            },
            ..HostDownloads::default()
        };
        let asked = shown(&listed(APP, None), &downloads);
        assert_eq!((asked.main, asked.beside), (None, None));
        let job_id = asked.block.and_then(|block| block.job_id);
        assert_eq!(job_id.as_deref(), Some("job"));
        let updating = listed(APP, Some(ArrowState::Updating));
        let block = shown(&updating, &HostDownloads::default()).block;
        assert_eq!(block.map(|block| block.verb).as_deref(), Some("Updating"));
    }
}
