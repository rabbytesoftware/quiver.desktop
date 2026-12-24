use super::{update_rows, InstalledRow, NewestJob, Release, UpdateFacts, UpdateRows};
use crate::arrow_details::invoke::{ActionFailure, StartAnswer};
use crate::domain::{ArrowDetail, ArrowEntry, ArrowState, LastReturn, Outcome};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;
use crate::{Error, Result};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCard {
    pub entry: Option<ArrowEntry>,
    pub available: Option<Release>,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub update_error: Option<ActionFailure>,
    pub check_error: Option<ActionFailure>,
    pub last_run: Option<LastReturn>,
    pub newest_job: NewestJob,
    pub row: Option<InstalledRow>,
    last_run_for: Option<(ArrowState, String)>,
}

impl UpdateCard {
    pub fn show(
        &mut self,
        entry: Option<ArrowEntry>,
    ) -> Option<String> {
        let run = entry
            .as_ref()
            .map(|entry| (entry.state, entry.version.clone()));
        self.entry = entry;
        if run == self.last_run_for {
            return None;
        }
        self.last_run_for = run;
        self.entry.as_ref().map(|entry| entry.namespace.clone())
    }

    pub fn begin_update(&mut self) {
        self.is_update_sent = true;
    }

    pub fn begin_check(&mut self) {
        self.is_check_sent = true;
        self.forget_errors();
    }

    pub fn checked(
        &mut self,
        found: std::result::Result<Option<Release>, ActionFailure>,
    ) {
        self.is_check_sent = false;
        match found {
            Ok(available) => {
                self.available = available;
                self.is_checked = true;
            }
            Err(failure) => self.check_error = Some(failure),
        }
    }

    pub fn answered(
        &mut self,
        answer: &Result<StartAnswer>,
    ) {
        self.is_update_sent = false;
        let is_replaced = matches!(answer, Err(Error::Replaced { .. }));
        let is_told_here = Self::is_all_told(answer) && !is_replaced;
        if Self::has_begun(answer) || is_told_here {
            self.forget_errors();
        }
        match answer {
            Ok(StartAnswer::UpToDate) => {
                self.available = None;
                self.is_checked = true;
            }
            Ok(StartAnswer::ReleaseFailed(failure)) => {
                self.update_error = Some(ActionFailure {
                    status: None,
                    message: failure.detail.clone(),
                });
            }
            Ok(_) | Err(Error::Replaced { .. }) => {}
            Err(error) => self.update_error = Some(error.into()),
        }
    }

    pub fn has_begun(answer: &Result<StartAnswer>) -> bool {
        matches!(answer, Ok(StartAnswer::Sent | StartAnswer::UnderWay))
    }

    pub fn is_all_told(answer: &Result<StartAnswer>) -> bool {
        matches!(
            answer,
            Err(_) | Ok(StartAnswer::UpToDate | StartAnswer::ReleaseFailed(_))
        )
    }

    pub fn read(
        &mut self,
        detail: Option<ArrowDetail>,
    ) {
        let Some(detail) = detail else {
            let row = self.row.take().unwrap_or_else(InstalledRow::unread);
            self.row = Some(InstalledRow {
                is_behind: true,
                ..row
            });
            return;
        };
        self.row = Some(InstalledRow::of(&detail));
        self.last_run = detail.last_return;
    }

    pub fn newest_job_in(
        &self,
        downloads: &HostDownloads,
        entries: &[ArrowEntry],
        tr: &Translator,
    ) -> NewestJob {
        let entry = self.entry.as_ref();
        entry.map_or(NewestJob::NoneOfTheRow, |entry| {
            NewestJob::of(entry, downloads, entries, tr)
        })
    }

    pub fn rows(&self) -> Option<UpdateRows> {
        let entry = self.entry.as_ref()?;
        let commit = self.row.as_ref().map(|row| row.commit.as_str());
        let installed = Release::at(&entry.version, commit.unwrap_or_default());
        Some(update_rows(&UpdateFacts {
            installed: &installed,
            available: self.available.as_ref(),
            row: self.row.as_ref(),
            state: entry.state,
            is_checked: self.is_checked,
            is_update_sent: self.is_update_sent,
            is_check_sent: self.is_check_sent,
            update_error: self.update_error.as_ref(),
            check_error: self.check_error.as_ref(),
            newest_job: &self.newest_job,
            failed_run: self.failed_run(entry.state),
        }))
    }

    fn failed_run(
        &self,
        state: ArrowState,
    ) -> Option<&LastReturn> {
        let last = self.last_run.as_ref()?;
        let has_failed = last.outcome == Outcome::Failed && state != ArrowState::Detached;
        has_failed.then_some(last)
    }

    fn forget_errors(&mut self) {
        self.update_error = None;
        self.check_error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::Action;
    use crate::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
    use crate::consent::ConsentQuestion;
    use crate::domain::{example_steps, StepStatus};
    use crate::library::fixtures::plain;

    fn failure() -> ActionFailure {
        ActionFailure {
            status: None,
            message: "nope".into(),
        }
    }

    fn entry(
        state: ArrowState,
        version: &str,
    ) -> Option<ArrowEntry> {
        Some(ArrowEntry {
            state,
            version: version.into(),
            ..plain("github.com/acme/app@v1")
        })
    }

    #[test]
    fn the_last_run_is_read_again_only_when_the_version_or_its_state_changes() {
        let mut card = UpdateCard::default();
        let read = Some("github.com/acme/app@v1".to_owned());
        for (entry, wanted) in [
            (None, None),
            (entry(ArrowState::Ready, "v1"), read.clone()),
            (entry(ArrowState::Ready, "v1"), None),
            (entry(ArrowState::Updating, "v1"), read.clone()),
            (entry(ArrowState::Ready, "v2"), read),
        ] {
            assert_eq!(card.show(entry), wanted);
        }
    }

    #[test]
    fn a_run_that_failed_is_told_unless_core_lost_the_arrow() {
        for (outcome, state, is_told) in [
            (Outcome::Failed, ArrowState::Ready, true),
            (Outcome::Failed, ArrowState::Detached, false),
            (Outcome::Success, ArrowState::Ready, false),
            (Outcome::Cancelled, ArrowState::Ready, false),
            (Outcome::Unknown, ArrowState::Ready, false),
        ] {
            let mut steps = example_steps(&[StepStatus::Failed]);
            steps[0].error = Some("exit 1".into());
            let card = UpdateCard {
                entry: entry(state, "v1"),
                last_run: Some(LastReturn {
                    outcome,
                    steps,
                    ..LastReturn::default()
                }),
                ..UpdateCard::default()
            };
            let told = card.rows().unwrap().problem.is_some();
            assert_eq!(told, is_told, "{outcome:?} {state:?}");
        }
    }

    #[test]
    fn a_check_forgets_what_failed_and_an_update_hides_it() {
        let failed = UpdateCard {
            update_error: Some(failure()),
            check_error: Some(failure()),
            ..UpdateCard::default()
        };
        let (mut updating, mut checking) = (failed.clone(), failed.clone());
        updating.begin_update();
        checking.begin_check();
        let sent = UpdateCard {
            is_update_sent: true,
            ..failed
        };
        assert_eq!(updating, sent);
        let sent = UpdateCard {
            is_check_sent: true,
            ..UpdateCard::default()
        };
        assert_eq!(checking, sent);
    }

    #[test]
    fn an_older_failure_is_over_only_when_an_update_has_begun_or_told_something_else() {
        let question = || ConsentQuestion {
            arrow: "Quiver Core".into(),
            action: Action::Update,
            groups: Vec::new(),
            permissions: Vec::new(),
        };
        for (answer, update_error, check_error) in [
            (Ok(StartAnswer::Sent), None, None),
            (Ok(StartAnswer::UnderWay), None, None),
            (Ok(StartAnswer::UpToDate), None, None),
            (
                Ok(StartAnswer::AskConsent(question())),
                Some(failure()),
                Some(failure()),
            ),
            (
                Err(Error::Replaced {
                    namespace: "github.com/acme/app@v1".into(),
                }),
                Some(failure()),
                Some(failure()),
            ),
            (
                Err(Error::HostChanged),
                Some(ActionFailure::from(&Error::HostChanged)),
                None,
            ),
        ] {
            let mut card = UpdateCard {
                update_error: Some(failure()),
                check_error: Some(failure()),
                is_update_sent: true,
                ..UpdateCard::default()
            };
            card.answered(&answer);
            let errors = (card.update_error, card.check_error);
            assert_eq!(errors, (update_error, check_error), "{answer:?}");
        }
    }

    #[test]
    fn a_row_that_could_not_be_read_keeps_what_was_known_and_may_be_behind() {
        let known = InstalledRow {
            commit: "a1".into(),
            installed_at: Some(1),
            is_behind: false,
        };
        let behind = InstalledRow {
            is_behind: true,
            ..known.clone()
        };
        for (before, after) in [(None, InstalledRow::unread()), (Some(known), behind)] {
            let mut card = UpdateCard {
                row: before,
                ..UpdateCard::default()
            };
            card.read(None);
            assert_eq!(card.row, Some(after));
        }
    }

    #[test]
    fn a_check_that_failed_keeps_what_was_found_before() {
        let mut card = UpdateCard::default();
        card.checked(Ok(Some(Release::named("v2"))));
        card.begin_check();
        card.checked(Err(failure()));
        let wanted = UpdateCard {
            available: Some(Release::named("v2")),
            is_checked: true,
            check_error: Some(failure()),
            ..UpdateCard::default()
        };
        assert_eq!(card, wanted);
    }

    fn after(answer: &Result<StartAnswer>) -> UpdateCard {
        let mut card = UpdateCard {
            available: Some(Release::named("v2")),
            is_update_sent: true,
            ..UpdateCard::default()
        };
        card.answered(answer);
        card
    }

    #[test]
    fn the_card_tells_what_came_of_an_update_and_leaves_the_rest_to_others() {
        let ahead = || UpdateCard {
            available: Some(Release::named("v2")),
            ..UpdateCard::default()
        };
        let failed = |update_error: ActionFailure| UpdateCard {
            update_error: Some(update_error),
            ..ahead()
        };
        let current = UpdateCard {
            is_checked: true,
            ..UpdateCard::default()
        };
        let no_asset = StartAnswer::ReleaseFailed(ReleaseFailure {
            kind: ReleaseResolveErrorKind::NoAsset,
            detail: "nope".into(),
        });
        let question = StartAnswer::AskConsent(ConsentQuestion {
            arrow: "Quiver Core".into(),
            action: Action::Update,
            groups: Vec::new(),
            permissions: Vec::new(),
        });
        let namespace = "github.com/acme/app@v1".to_owned();
        let changed = ActionFailure::from(&Error::HostChanged);
        for (answer, card, is_all_told) in [
            (Ok(StartAnswer::Sent), ahead(), false),
            (Ok(StartAnswer::UnderWay), ahead(), false),
            (Ok(question), ahead(), false),
            (Ok(StartAnswer::UpToDate), current, true),
            (Ok(no_asset), failed(failure()), true),
            (Err(Error::Replaced { namespace }), ahead(), true),
            (Err(Error::HostChanged), failed(changed), true),
        ] {
            let told = (after(&answer), UpdateCard::is_all_told(&answer));
            assert_eq!(told, (card, is_all_told), "{answer:?}");
        }
    }
}
