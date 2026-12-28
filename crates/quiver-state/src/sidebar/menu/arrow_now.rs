use crate::arrow_details::banner::Offer;
use crate::arrow_details::live::{known_by_row, with_live};
use crate::arrow_details::removal::{is_still_offered, removal_to_ask, Removal};
use crate::arrow_details::settings_dialog::Management;
use crate::arrow_details::unfit::{is_unfit, is_unfit_as_read};
use crate::domain::{ArrowDetail, ArrowEntry};
use crate::downloads::HostDownloads;
use crate::tile::Interface;

#[derive(Clone, Copy, Debug)]
pub struct ArrowNow<'a> {
    pub read: Option<&'a ArrowDetail>,
    pub row: Option<&'a ArrowEntry>,
    pub entries: &'a [ArrowEntry],
    pub is_leaving: bool,
    pub downloads: &'a HostDownloads,
    pub platform: &'a str,
}

impl ArrowNow<'_> {
    pub fn detail(&self) -> Option<ArrowDetail> {
        let Some(read) = self.read else {
            return self.row.map(known_by_row);
        };
        let by_row = || self.row.and_then(|row| row.startable);
        Some(ArrowDetail {
            startable: read.startable.or_else(by_row),
            ..read.clone()
        })
    }

    pub fn offer(
        &self,
        detail: &ArrowDetail,
    ) -> Offer {
        Offer::of(detail, self.downloads, self.platform)
    }

    pub fn is_unfit(
        &self,
        detail: &ArrowDetail,
    ) -> bool {
        if !detail.targets.is_empty() {
            return is_unfit_as_read(detail, self.platform);
        }
        let row = self.row;
        row.is_some_and(|row| is_unfit(&row.compatible_os, self.platform))
    }

    pub fn removal_to_ask(&self) -> Option<Removal> {
        let row = self.row?;
        let detail = with_live(self.detail()?, Some(row));
        removal_to_ask(&detail, self.downloads.active_job(&detail.namespace))
    }

    pub fn removals(
        &self,
        detail: &ArrowDetail,
    ) -> Vec<Management> {
        if self.is_leaving {
            return Vec::new();
        }
        let job = self.downloads.active_job(&detail.namespace);
        Management::all_of(&with_live(detail.clone(), self.row), job, self.entries)
    }

    pub fn still_offers(
        &self,
        removal: Removal,
    ) -> bool {
        let Some(asked_about) = self.detail().filter(|_| !self.is_leaving) else {
            return false;
        };
        let job = self.downloads.active_job(&asked_about.namespace);
        is_still_offered(removal, &asked_about, self.row, job)
    }

    pub fn interface(&self) -> Interface {
        self.row.map(Interface::from).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, GAME, PLATFORM};
    use crate::arrow_details::banner::{Action, UNINSTALL};
    use crate::domain::{ActiveRun, ArrowState, LastReturn, Outcome};
    use crate::library::fixtures::plain;

    fn uninstall_failed() -> ArrowDetail {
        ArrowDetail {
            user_installed: true,
            last_return: Some(LastReturn {
                method: UNINSTALL.into(),
                outcome: Outcome::Failed,
                ..LastReturn::default()
            }),
            ..game(ArrowState::Ready)
        }
    }

    fn offered(
        read: Option<&ArrowDetail>,
        row: &ArrowEntry,
    ) -> Vec<Action> {
        let now = ArrowNow {
            read,
            row: Some(row),
            entries: &[],
            is_leaving: false,
            downloads: &HostDownloads::default(),
            platform: PLATFORM,
        };
        let detail = now.detail().unwrap();
        now.offer(&detail).into_actions()
    }

    #[test]
    fn without_an_answer_the_row_still_says_what_starts_and_stops() {
        for (state, startable, expected) in [
            (ArrowState::Ready, Some(true), vec![Action::Start]),
            (ArrowState::Ready, None, vec![Action::Start]),
            (ArrowState::Ready, Some(false), vec![]),
            (
                ArrowState::Outdated,
                None,
                vec![Action::Update, Action::Start],
            ),
            (ArrowState::Outdated, Some(false), vec![Action::Update]),
            (
                ArrowState::Running,
                None,
                vec![Action::Stop, Action::Restart],
            ),
            (ArrowState::Running, Some(false), vec![Action::Stop]),
            (ArrowState::Detached, None, vec![Action::Stop]),
        ] {
            let row = ArrowEntry {
                state,
                startable,
                ..plain(GAME)
            };
            assert_eq!(offered(None, &row), expected, "{state:?} {startable:?}");
        }
    }

    #[test]
    fn a_row_that_cannot_start_takes_start_from_what_was_read() {
        let read = game(ArrowState::Ready);
        let row = ArrowEntry {
            startable: Some(false),
            ..plain(GAME)
        };
        let methods = ["wipe", "restore", "map"].map(|name| Action::Run(name.into()));
        assert_eq!(offered(Some(&read), &row), methods);
    }

    #[test]
    fn a_row_asks_only_for_what_its_live_state_allows() {
        let row = |state| ArrowEntry {
            state,
            ..plain(GAME)
        };
        let with_a_run_beside = ArrowEntry {
            side_run: Some(ActiveRun::default()),
            ..row(ArrowState::Ready)
        };
        for (row, expected) in [
            (row(ArrowState::Ready), Some(Removal::Uninstall)),
            (row(ArrowState::Absent), Some(Removal::RemoveFromLibrary)),
            (row(ArrowState::Running), None),
            (with_a_run_beside, None),
        ] {
            let read = game(ArrowState::Ready);
            let now = ArrowNow {
                read: Some(&read),
                row: Some(&row),
                entries: &[],
                is_leaving: false,
                downloads: &HostDownloads::default(),
                platform: PLATFORM,
            };
            assert_eq!(now.removal_to_ask(), expected, "{row:?}");
        }
    }

    #[test]
    fn a_removal_that_was_picked_counts_while_the_arrow_offers_it() {
        let uninstall = (Removal::Uninstall, ArrowState::Ready);
        let leave = (Removal::RemoveFromLibrary, ArrowState::Ready);
        for ((removal, state), read, is_leaving, expected) in [
            (uninstall, None, false, true),
            (uninstall, None, true, false),
            (
                (Removal::Uninstall, ArrowState::Running),
                None,
                false,
                false,
            ),
            ((Removal::Uninstall, ArrowState::Absent), None, false, false),
            (leave, None, false, false),
            (leave, Some(uninstall_failed()), false, true),
            (leave, Some(game(ArrowState::Ready)), false, false),
        ] {
            let row = ArrowEntry {
                state,
                ..plain(GAME)
            };
            let now = ArrowNow {
                read: read.as_ref(),
                row: Some(&row),
                entries: &[],
                is_leaving,
                downloads: &HostDownloads::default(),
                platform: PLATFORM,
            };
            let case = (removal, state, is_leaving);
            assert_eq!(now.still_offers(removal), expected, "{case:?}");
        }
    }

    #[test]
    fn what_was_just_read_is_newer_than_the_row() {
        let read = game(ArrowState::Detached);
        let row = ArrowEntry {
            state: ArrowState::Running,
            ..plain(GAME)
        };
        assert_eq!(offered(Some(&read), &row), [Action::Stop]);
    }
}
