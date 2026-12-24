use super::{TileInput, TileKind};
use crate::arrow_details::banner::{Action, Offer};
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
    ) -> Self {
        Self {
            job: downloads.card_job(&self.namespace),
            offered: self.offered_beside(downloads),
            ..self
        }
    }

    fn offered_beside(
        &self,
        downloads: &HostDownloads,
    ) -> Option<Action> {
        if self.kind == TileKind::Collection {
            return None;
        }
        let Offer { main, icons, .. } = Offer::of(&self.known(), downloads, NO_PLATFORM);
        main.into_iter()
            .chain(icons)
            .find(|action| !is_switch(action))
    }

    fn known(&self) -> ArrowDetail {
        ArrowDetail {
            namespace: self.namespace.clone(),
            state: self.state.unwrap_or_default(),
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
        for (state, verb, stage, alone, beside_the_job) in [
            (Absent, Install, Queued, Action::Install, None),
            (
                Outdated,
                Update,
                Downloading,
                Action::Update,
                Some(Action::Start),
            ),
            (Ready, Update, Queued, Action::Start, Some(Action::Start)),
            (Ready, Switch, Queued, Action::Start, None),
            (Ready, Update, Installing, Action::Start, None),
            (Detached, Switch, Queued, Action::Stop, Some(Action::Stop)),
            (Ready, Switch, Failed, Action::Start, Some(Action::Start)),
        ] {
            let offered = |downloads: &HostDownloads| card(state).with_downloads(downloads).offered;
            let case = format!("{state:?} {verb:?} {stage:?}");
            assert_eq!(offered(&HostDownloads::default()), Some(alone), "{case}");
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
        for input in [working, nothing_to_run, collection] {
            let offered = input.with_downloads(&HostDownloads::default()).offered;
            assert_eq!(offered, None);
        }
    }
}
