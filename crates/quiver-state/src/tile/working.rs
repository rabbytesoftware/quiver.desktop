use super::TileInput;
use crate::arrow_details::banner::share_done;
use crate::domain::{ArrowEntry, ArrowState};

pub(super) fn steps_done(entry: &ArrowEntry) -> Option<f32> {
    let is_working = matches!(
        entry.state,
        ArrowState::Installing | ArrowState::Updating | ArrowState::Uninstalling
    );
    is_working.then(|| {
        let share = entry.active_run.as_ref().and_then(share_done);
        share.unwrap_or_default()
    })
}

pub(crate) fn runs_a_method_at_rest(entry: &ArrowEntry) -> bool {
    entry.state.has_stopped() && entry.active_run.is_some()
}

impl TileInput {
    pub fn progress(
        &self,
        downloaded: Option<f32>,
    ) -> Option<f32> {
        let loads = self.job.as_ref().is_some_and(|job| !job.has_started());
        match loads {
            true => downloaded,
            false => downloaded.or(self.steps_done),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{example_step, ActiveRun, DownloadVerb, StepStatus};
    use crate::downloads::{CardJob, CardStage};
    use crate::library::fixtures::entry;

    #[test]
    fn a_card_at_work_shows_how_far_it_is() {
        let run = ActiveRun {
            steps: vec![
                example_step(0, "Download", StepStatus::Completed),
                example_step(1, "Unpack", StepStatus::Pending),
            ],
            ..ActiveRun::default()
        };
        for (state, run, downloaded, share) in [
            (ArrowState::Installing, Some(run.clone()), None, Some(0.5)),
            (
                ArrowState::Updating,
                Some(run.clone()),
                Some(0.2),
                Some(0.2),
            ),
            (ArrowState::Uninstalling, None, None, Some(0.0)),
            (ArrowState::Ready, None, None, None),
            (ArrowState::Running, Some(run), None, None),
        ] {
            let row = ArrowEntry {
                state,
                active_run: run,
                ..entry("github.com/a/b@stable", "B")
            };
            let card = TileInput::from_arrow_entry(&row);
            assert_eq!(card.progress(downloaded), share, "{state:?}");
        }
    }

    #[test]
    fn a_method_of_an_arrow_at_rest_is_told_apart_from_the_run_of_one_that_is_up() {
        let run = || Some(ActiveRun::default());
        for (state, active_run, is_working) in [
            (ArrowState::Ready, run(), true),
            (ArrowState::Outdated, run(), true),
            (ArrowState::Ready, None, false),
            (ArrowState::Running, run(), false),
            (ArrowState::Updating, run(), false),
        ] {
            let row = ArrowEntry {
                state,
                active_run,
                ..entry("github.com/a/b@stable", "B")
            };
            let card = TileInput::from_arrow_entry(&row);
            assert_eq!(card.runs_a_method, is_working, "{state:?}");
        }
    }

    #[test]
    fn a_card_that_waits_or_loads_shows_no_share_of_its_steps() {
        let of = |stage| TileInput {
            steps_done: Some(0.5),
            job: Some(CardJob {
                stage,
                verb: DownloadVerb::Install,
            }),
            ..TileInput::arrow("github.com/a/b@stable", "B")
        };
        for (stage, downloaded, share) in [
            (CardStage::Waiting, None, None),
            (CardStage::Downloading, None, None),
            (CardStage::Downloading, Some(0.2), Some(0.2)),
            (CardStage::Installing, None, Some(0.5)),
        ] {
            assert_eq!(of(stage).progress(downloaded), share, "{stage:?}");
        }
    }
}
