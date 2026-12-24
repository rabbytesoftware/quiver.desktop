use super::{update_rows, UpdateFacts, UpdateRows};
use crate::arrow_details::invoke::ActionFailure;
use crate::domain::{ArrowEntry, ArrowState, LastReturn, Outcome};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCard {
    pub entry: Option<ArrowEntry>,
    pub available: Option<String>,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub update_error: Option<ActionFailure>,
    pub check_error: Option<ActionFailure>,
    pub last_run: Option<LastReturn>,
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
        self.forget_errors();
    }

    pub fn begin_check(&mut self) {
        self.is_check_sent = true;
        self.forget_errors();
    }

    pub fn checked(
        &mut self,
        found: Result<Option<String>, ActionFailure>,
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

    pub fn rows(&self) -> Option<UpdateRows> {
        let entry = self.entry.as_ref()?;
        Some(update_rows(&UpdateFacts {
            installed: &entry.version,
            available: self.available.as_deref(),
            state: entry.state,
            is_checked: self.is_checked,
            is_update_sent: self.is_update_sent,
            is_check_sent: self.is_check_sent,
            update_error: self.update_error.as_ref(),
            check_error: self.check_error.as_ref(),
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
    use crate::library::fixtures::plain;
    use crate::settings::UpdateNote;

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
            let card = UpdateCard {
                entry: entry(state, "v1"),
                last_run: Some(LastReturn {
                    outcome,
                    ..LastReturn::default()
                }),
                ..UpdateCard::default()
            };
            let told = card.rows().unwrap().note == UpdateNote::FailedRun(None);
            assert_eq!(told, is_told, "{outcome:?} {state:?}");
        }
    }

    #[test]
    fn asking_again_forgets_what_failed() {
        let failed = UpdateCard {
            update_error: Some(failure()),
            check_error: Some(failure()),
            ..UpdateCard::default()
        };
        let (mut updating, mut checking) = (failed.clone(), failed);
        updating.begin_update();
        checking.begin_check();
        let sent = UpdateCard {
            is_update_sent: true,
            ..UpdateCard::default()
        };
        assert_eq!(updating, sent);
        let sent = UpdateCard {
            is_check_sent: true,
            ..UpdateCard::default()
        };
        assert_eq!(checking, sent);
    }

    #[test]
    fn a_check_that_failed_keeps_what_was_found_before() {
        let mut card = UpdateCard::default();
        card.checked(Ok(Some("v2".into())));
        card.begin_check();
        card.checked(Err(failure()));
        let wanted = UpdateCard {
            available: Some("v2".into()),
            is_checked: true,
            check_error: Some(failure()),
            ..UpdateCard::default()
        };
        assert_eq!(card, wanted);
    }
}
