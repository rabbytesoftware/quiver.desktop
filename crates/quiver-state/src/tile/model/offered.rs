use super::{TileInput, TileKind};
use crate::arrow_details::banner::{Action, Offer};
use crate::arrow_details::unfit::is_unfit;
use crate::domain::{ActiveRun, ArrowDetail};
use crate::downloads::HostDownloads;

const NO_PLATFORM: &str = "";

fn is_switch(action: &Action) -> bool {
    matches!(action, Action::Switch { .. })
}

impl TileInput {
    pub fn with_downloads(
        self,
        downloads: &HostDownloads,
        name_of: impl Fn(&str) -> String,
    ) -> Self {
        Self {
            job: downloads.card_job(&self.namespace, name_of),
            offered: self.offered_beside(downloads),
            ..self
        }
    }

    fn offered_beside(
        &self,
        downloads: &HostDownloads,
    ) -> Vec<Action> {
        if self.kind == TileKind::Collection {
            return Vec::new();
        }
        let Offer { main, icons, .. } = Offer::of(&self.known(), downloads, NO_PLATFORM);
        main.into_iter()
            .chain(icons)
            .filter(|action| !is_switch(action))
            .collect()
    }

    pub(crate) fn is_unfit(&self) -> bool {
        let host = self.host_platform.as_deref();
        !self.starts_on_the_host && is_unfit(&self.marks.compatible_os, host.unwrap_or(NO_PLATFORM))
    }

    fn known(&self) -> ArrowDetail {
        ArrowDetail {
            namespace: self.namespace.clone(),
            state: self.state.unwrap_or_default(),
            awaits_state: self.state.is_none(),
            user_installed: self.user_installed,
            startable: Some(self.can_start),
            active_run: self.runs_a_method.then(ActiveRun::default),
            ..ArrowDetail::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{job, GAME};
    use crate::domain::{ArrowState, DownloadStage, DownloadVerb};

    fn card(state: ArrowState) -> TileInput {
        TileInput {
            user_installed: true,
            state: Some(state),
            can_start: true,
            ..TileInput::arrow(GAME, "Game")
        }
    }

    #[test]
    fn a_card_never_offers_what_a_job_of_its_arrow_already_does() {
        use ArrowState::{Absent, Detached, Outdated, Ready};
        use DownloadStage::{Downloading, Failed, Installing, Queued};
        use DownloadVerb::{Install, Switch, Update};
        let start = || vec![Action::Start];
        let stop = || vec![Action::Stop];
        let update = vec![Action::Update, Action::Start];
        for (state, verb, stage, alone, beside_the_job) in [
            (Absent, Install, Queued, vec![Action::Install], vec![]),
            (Outdated, Update, Downloading, update, start()),
            (Ready, Update, Queued, start(), start()),
            (Ready, Switch, Queued, start(), vec![]),
            (Ready, Update, Installing, start(), vec![]),
            (Detached, Switch, Queued, stop(), stop()),
            (Ready, Switch, Failed, start(), start()),
        ] {
            let offered = |downloads: &HostDownloads| {
                card(state).with_downloads(downloads, str::to_owned).offered
            };
            let case = format!("{state:?} {verb:?} {stage:?}");
            assert_eq!(offered(&HostDownloads::default()), alone, "{case}");
            assert_eq!(
                offered(&job(verb, stage, Some(0))),
                beside_the_job,
                "{case}"
            );
        }
    }

    #[test]
    fn a_method_at_work_what_cannot_start_and_a_collection_offer_nothing() {
        let working = TileInput {
            runs_a_method: true,
            ..card(ArrowState::Ready)
        };
        let nothing_to_run = TileInput {
            can_start: false,
            ..card(ArrowState::Ready)
        };
        let collection = TileInput {
            kind: TileKind::Collection,
            ..card(ArrowState::Ready)
        };
        let untold = TileInput {
            state: None,
            ..card(ArrowState::Ready)
        };
        for input in [working, nothing_to_run, collection, untold] {
            let offered = input
                .with_downloads(&HostDownloads::default(), str::to_owned)
                .offered;
            assert_eq!(offered, []);
        }
    }
}
