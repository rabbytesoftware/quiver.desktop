use super::TileInput;
use crate::domain::ArrowDetail;
use crate::sidebar::{ArrowMenu, ArrowNow, MenuLine};

impl TileInput {
    pub fn menu(
        &self,
        now: &ArrowNow<'_>,
    ) -> Vec<MenuLine> {
        match self.detail(now) {
            Some(detail) => ArrowMenu::of(detail, now)
                .listed_for(&self.marks.compatible_os, now.platform)
                .of_card(),
            None => ArrowMenu::only_open(),
        }
    }

    fn detail(
        &self,
        now: &ArrowNow<'_>,
    ) -> Option<ArrowDetail> {
        let known = match self.user_installed {
            true => now.detail()?,
            false => ArrowDetail::default(),
        };
        Some(ArrowDetail {
            namespace: self.namespace.clone(),
            name: self.name.clone(),
            ..known
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::banner::example_game::{game, job, run, GAME, PLATFORM};
    use crate::arrow_details::banner::Action;
    use crate::domain::{
        ActiveRun, ArrowEntry, ArrowState, ArrowSurface, DownloadStage, DownloadVerb, SurfaceMode,
    };
    use crate::downloads::HostDownloads;
    use crate::library::fixtures::plain;
    use crate::sidebar::MenuCommand;
    use crate::sidebar::MenuLabel;

    fn card(
        namespace: &str,
        user_installed: bool,
    ) -> TileInput {
        TileInput {
            user_installed,
            ..TileInput::arrow(namespace, "Game")
        }
    }

    fn offered(
        card: &TileInput,
        now: &ArrowNow<'_>,
    ) -> Vec<Action> {
        let action = |line| match line {
            MenuLine::Item(item) => match item.command {
                MenuCommand::Act(action) => Some(action),
                _ => None,
            },
            _ => None,
        };
        card.menu(now).into_iter().filter_map(action).collect()
    }

    #[test]
    fn a_card_of_something_found_is_installed_or_added_once() {
        const OWN: &str = "github.com/rabbytesoftware/quiver.core";
        let idle = HostDownloads::default();
        let waiting = job(DownloadVerb::Install, DownloadStage::Waiting, Some(1));
        let install_or_add = vec![Action::Install, Action::AddToLibrary];
        for (namespace, downloads, expected) in [
            (GAME, &idle, install_or_add),
            (GAME, &waiting, vec![]),
            (OWN, &idle, vec![Action::Install]),
        ] {
            let now = ArrowNow {
                read: None,
                row: None,
                entries: &[],
                is_leaving: false,
                downloads,
                platform: PLATFORM,
            };
            assert_eq!(offered(&card(namespace, false), &now), expected);
        }
    }

    #[test]
    fn a_method_beside_a_run_leaves_the_card_its_page_its_stop_and_its_window() {
        let surface = ArrowSurface {
            mode: SurfaceMode::Listen,
            path: "/".into(),
            ready: true,
        };
        let row = ArrowEntry {
            state: ArrowState::Running,
            active_run: Some(ActiveRun {
                surface: Some(surface),
                ..run("_execute")
            }),
            beside_run: Some(run("backup")),
            ..plain(GAME)
        };
        let read = ArrowDetail {
            beside_run: Some(run("backup")),
            ..game(ArrowState::Running)
        };
        let now = ArrowNow {
            read: Some(&read),
            row: Some(&row),
            entries: &[],
            is_leaving: false,
            downloads: &HostDownloads::default(),
            platform: PLATFORM,
        };
        let commands: Vec<MenuCommand> = card(GAME, true)
            .menu(&now)
            .into_iter()
            .filter_map(|line| match line {
                MenuLine::Item(item) => Some(item.command),
                _ => None,
            })
            .collect();
        assert_eq!(
            commands,
            [
                MenuCommand::OpenPage,
                MenuCommand::Act(Action::Stop),
                MenuCommand::OpenWindow,
                MenuCommand::ArrowSettings,
                MenuCommand::Inspect,
            ]
        );
    }

    #[test]
    fn a_card_of_the_library_offers_what_its_arrow_does_now() {
        let row = plain(GAME);
        let read = game(ArrowState::Detached);
        for (read, row, expected) in [
            (Some(&read), Some(&row), vec![Action::Stop]),
            (None, Some(&row), vec![Action::Start]),
            (None, None, vec![]),
        ] {
            let now = ArrowNow {
                read,
                row,
                entries: &[],
                is_leaving: false,
                downloads: &HostDownloads::default(),
                platform: PLATFORM,
            };
            assert_eq!(offered(&card(GAME, true), &now), expected);
        }
    }

    #[test]
    fn the_menu_of_a_card_switches_off_what_the_host_cannot_install() {
        let now = ArrowNow {
            read: None,
            row: None,
            entries: &[],
            is_leaving: false,
            downloads: &HostDownloads::default(),
            platform: "darwin/arm64",
        };
        let mut card = card(GAME, false);
        card.marks.compatible_os = vec!["linux/amd64".into()];
        let install = MenuLine::Off(MenuLabel::Of(Action::Install));
        assert!(card.menu(&now).contains(&install));
        assert_eq!(offered(&card, &now), [Action::AddToLibrary]);
    }
}
