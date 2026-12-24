use super::{drop_on_page_menu, MenuLine};
use crate::arrow_details::banner::Offer;
use crate::arrow_details::live::known_by_row;
use crate::domain::{ArrowDetail, ArrowEntry};
use crate::downloads::HostDownloads;
use crate::tile::Interface;

#[derive(Clone, Copy, Debug)]
pub struct ArrowNow<'a> {
    pub read: Option<&'a ArrowDetail>,
    pub row: Option<&'a ArrowEntry>,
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

    pub fn dropped_on_page(&self) -> Vec<MenuLine> {
        let Some(detail) = self.detail() else {
            return Vec::new();
        };
        let job = self.downloads.active_job(&detail.namespace);
        drop_on_page_menu(&detail, job).unwrap_or_default()
    }

    pub fn interface(&self) -> Interface {
        self.row.map(Interface::from).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, GAME, PLATFORM};
    use crate::arrow_details::banner::Action;
    use crate::domain::ArrowState;
    use crate::library::fixtures::plain;

    fn offered(
        read: Option<&ArrowDetail>,
        row: &ArrowEntry,
    ) -> Vec<Action> {
        let now = ArrowNow {
            read,
            row: Some(row),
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
    fn a_dropped_row_offers_its_removals_or_nothing() {
        let offered = |state| {
            let (read, row) = (game(state), plain(GAME));
            let now = ArrowNow {
                read: Some(&read),
                row: Some(&row),
                downloads: &HostDownloads::default(),
                platform: PLATFORM,
            };
            now.dropped_on_page()
        };
        for state in [ArrowState::Ready, ArrowState::Running] {
            let expected = drop_on_page_menu(&game(state), None).unwrap_or_default();
            assert_eq!(offered(state), expected, "{state:?}");
        }
        assert_eq!(offered(ArrowState::Running), []);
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
