use crate::arrow_details::banner::{action_row, Action, ProgressBlock};
use crate::arrow_details::live::known_by_row;
use crate::arrow_details::page::{not_made_for, PageNotice};
use crate::arrow_details::unfit::{is_unfit, is_unfit_row};
use crate::domain::ArrowDetail;
use crate::downloads::HostDownloads;
use crate::i18n::Translator;
use crate::library::ListedArrow;
use crate::namespace::at_version;

const NO_PLATFORM: &str = "";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Featured {
    pub namespace: String,
    pub name: String,
    pub main: Option<Action>,
    pub beside: Option<Action>,
    pub block: Option<ProgressBlock>,
    pub notice: Option<PageNotice>,
}

impl Featured {
    pub fn of(
        listed: &ListedArrow,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> String,
        platform: &str,
        translator: &Translator,
    ) -> Self {
        let is_unfit = match &listed.row {
            Some(row) => is_unfit_row(row, platform),
            None => is_unfit(&listed.found.compatible_os, platform),
        };
        let known = Self::known(listed, downloads, name_of, translator);
        let would_install = known.main.as_ref().is_some_and(Action::installs);
        let found = &listed.found.name;
        Self {
            name: listed.row.as_ref().map_or(found, |row| &row.name).clone(),
            notice: (would_install && is_unfit).then(|| not_made_for(platform, translator)),
            ..known
        }
    }

    pub fn is_off(
        &self,
        action: &Action,
    ) -> bool {
        self.notice.is_some() && action.installs()
    }

    fn known(
        listed: &ListedArrow,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> String,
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
                ..Self::from_detail(&absent, downloads, name_of, translator)
            };
        };
        Self::from_detail(&known_by_row(row), downloads, name_of, translator)
    }

    fn from_detail(
        detail: &ArrowDetail,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> String,
        translator: &Translator,
    ) -> Self {
        let row = action_row(detail, downloads, NO_PLATFORM, name_of, translator);
        Self {
            namespace: detail.namespace.clone(),
            name: detail.name.clone(),
            main: row.main,
            beside: row.icons.into_iter().chain(row.menu).next(),
            block: row.block,
            notice: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        ArrowEntry, ArrowState, DownloadJob, DownloadQueue, DownloadStage, DownloadVerb,
        SearchEntry,
    };
    use crate::library::fixtures::plain;
    use crate::search::relevance::fixtures::entry as found;

    const APP: &str = "github.com/a/app";
    const OWN: &str = "github.com/rabbytesoftware/quiver.core";

    const HOST: &str = "darwin/arm64";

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
        Featured::of(
            listed,
            downloads,
            str::to_owned,
            HOST,
            &Translator::default(),
        )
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

    #[test]
    fn what_is_not_made_for_the_host_says_so_and_cannot_be_installed() {
        for (state, made_for, expected) in [
            (None, "linux/amd64", Some("Not made for macOS · arm64")),
            (None, HOST, None),
            (Some(ArrowState::Ready), "linux/amd64", None),
        ] {
            let mut listed = listed(APP, state);
            listed.found.compatible_os = vec![made_for.into()];
            if let Some(row) = &mut listed.row {
                row.compatible_os = vec![made_for.into()];
            }
            let featured = shown(&listed, &HostDownloads::default());
            let line = featured.notice.as_ref().map(|notice| notice.line.as_str());
            assert_eq!(line, expected, "{state:?} {made_for}");
            assert_eq!(featured.is_off(&Action::Install), expected.is_some());
        }
    }
}
