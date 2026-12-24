use super::TileInput;
use crate::arrow_details::banner::{available_methods, Situation};
use crate::arrow_details::{facts_from_detail, ArrowActionKind, ArrowFacts, RunState};
use crate::domain::{is_quiver_own_component, ArrowDetail};
use crate::sidebar::{ArrowMenu, MenuCommand, MenuLine};

impl TileInput {
    pub fn menu(
        &self,
        detail: Option<&ArrowDetail>,
    ) -> Vec<MenuLine> {
        let platform = self.host_platform.as_deref().unwrap_or_default();
        let facts = detail.map_or_else(
            || self.facts(),
            |detail| facts_from_detail(detail, platform),
        );
        let situation = detail.map(|detail| Situation::of(detail, None));
        let is_at_work = situation.map_or(self.runs_a_method, |now| now == Situation::Working);
        if is_at_work || (self.job.is_some() && !self.has_installed(&facts)) {
            return ArrowMenu::of_card_at_work();
        }
        if !self.user_installed {
            return ArrowMenu::of_found_card(!is_quiver_own_component(&self.namespace));
        }
        let facts = self.beside_the_job(facts);
        let methods = detail.map_or_else(Vec::new, |detail| available_methods(detail, platform));
        let menu = ArrowMenu {
            facts: &facts,
            methods: &methods,
            interface: self.interface,
        };
        let is_beside_a_method = situation == Some(Situation::MethodBeside);
        kept(menu.of_card(), |command| match is_beside_a_method {
            true => self.carries_out(command) && leaves_a_method_alone(command),
            false => self.carries_out(command),
        })
    }

    fn carries_out(
        &self,
        command: &MenuCommand,
    ) -> bool {
        match command {
            MenuCommand::OpenPage | MenuCommand::OpenWindow => true,
            MenuCommand::Run(kind) => self.job.is_none_or(|job| job.allows(*kind)),
            MenuCommand::RunMethod(_) => self.job.is_none_or(|job| !job.has_started()),
            _ => false,
        }
    }

    fn has_installed(
        &self,
        facts: &ArrowFacts,
    ) -> bool {
        self.user_installed && facts.state.is_installed()
    }

    fn beside_the_job(
        &self,
        facts: ArrowFacts,
    ) -> ArrowFacts {
        match (self.job, facts.state) {
            (Some(_), RunState::Outdated) => ArrowFacts {
                state: RunState::Ready,
                ..facts
            },
            _ => facts,
        }
    }

    fn facts(&self) -> ArrowFacts {
        ArrowFacts {
            namespace: self.namespace.clone(),
            state: self.state.unwrap_or_default(),
            user_installed: true,
            ..ArrowFacts::default()
        }
    }
}

fn leaves_a_method_alone(command: &MenuCommand) -> bool {
    matches!(
        command,
        MenuCommand::OpenPage | MenuCommand::Run(ArrowActionKind::Stop)
    )
}

fn kept(
    lines: Vec<MenuLine>,
    is_kept: impl Fn(&MenuCommand) -> bool,
) -> Vec<MenuLine> {
    let is_kept = |line: &&MenuLine| match line {
        MenuLine::Item(item) => is_kept(&item.command),
        _ => false,
    };
    let groups = lines.split(|line| *line == MenuLine::Separator);
    MenuLine::separated(groups.map(|group| group.iter().filter(is_kept).cloned().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        ActiveRun, ArrowLifecycle, ArrowRequirement, ArrowState, ArrowTarget, DownloadVerb,
        MethodKind, OfferedMethod,
    };
    use crate::downloads::{CardJob, CardStage};
    use crate::tile::Interface;

    const GAME: &str = "github.com/a/game@stable";
    const PLATFORM: &str = "linux/amd64";

    fn card(
        state: RunState,
        user_installed: bool,
    ) -> TileInput {
        TileInput {
            state: Some(state),
            user_installed,
            ..TileInput::arrow(GAME, "Game")
        }
    }

    fn commands(lines: &[MenuLine]) -> Vec<Option<MenuCommand>> {
        let command = |line: &MenuLine| match line {
            MenuLine::Item(item) => Some(item.command.clone()),
            _ => None,
        };
        lines.iter().map(command).collect()
    }

    #[test]
    fn a_card_offers_only_what_it_can_carry_out() {
        use ArrowActionKind::{AddToLibrary, Install};
        let detail = ArrowDetail {
            namespace: GAME.into(),
            state: ArrowState::Ready,
            user_installed: true,
            methods: Some(vec![OfferedMethod {
                name: "backup".into(),
                kind: MethodKind::Custom,
                available_in: vec![ArrowState::Ready],
                ..OfferedMethod::default()
            }]),
            ..ArrowDetail::default()
        };
        let open = || Some(MenuCommand::OpenPage);
        let run = |kind| Some(MenuCommand::Run(kind));
        for (card, detail, expected) in [
            (
                card(RunState::Absent, false),
                None,
                vec![open(), None, run(Install), None, run(AddToLibrary)],
            ),
            (card(RunState::Ready, true), None, vec![open()]),
            (
                card(RunState::Ready, true),
                Some(&detail),
                vec![open(), None, Some(MenuCommand::RunMethod("backup".into()))],
            ),
        ] {
            assert_eq!(commands(&card.menu(detail)), expected);
        }
    }

    #[test]
    fn a_card_opens_the_window_of_an_arrow_whose_interface_answers() {
        for (interface, expected) in [(Interface::None, false), (Interface::Window, true)] {
            let card = TileInput {
                interface,
                host_platform: Some(PLATFORM.into()),
                ..card(RunState::Running, true)
            };
            let offered = offered(&card, Some(&at_core(ArrowState::Running)));
            assert_eq!(offered.contains(&MenuCommand::OpenWindow), expected);
        }
    }

    fn at_core(state: ArrowState) -> ArrowDetail {
        let start = serde_json::json!({
            "type": "run", "title": "Serve", "command": "serve", "elevated": false, "timeout": ""
        });
        let lifecycle = ArrowLifecycle {
            execute: vec![serde_json::from_value(start).unwrap()],
            ..ArrowLifecycle::default()
        };
        ArrowDetail {
            namespace: GAME.into(),
            state,
            user_installed: true,
            methods: Some(vec![OfferedMethod {
                name: "backup".into(),
                kind: MethodKind::Custom,
                available_in: vec![ArrowState::Ready, ArrowState::Outdated, ArrowState::Running],
                ..OfferedMethod::default()
            }]),
            targets: vec![ArrowTarget {
                platform: PLATFORM.into(),
                requirement: ArrowRequirement::default(),
                lifecycle,
                ..ArrowTarget::default()
            }],
            ..ArrowDetail::default()
        }
    }

    fn offered(
        card: &TileInput,
        detail: Option<&ArrowDetail>,
    ) -> Vec<MenuCommand> {
        commands(&card.menu(detail)).into_iter().flatten().collect()
    }

    #[test]
    fn the_menu_leaves_out_what_the_job_of_the_arrow_already_does() {
        use ArrowActionKind::{Execute, Restart, Stop, Update as RunUpdate};
        use CardStage::{Downloading, Installing, Paused, Waiting};
        use DownloadVerb::{Install, Switch, Update};
        use MenuCommand::{OpenPage, Run};
        let backup = || MenuCommand::RunMethod("backup".into());
        let only_open = || vec![OpenPage];
        let job = |stage, verb| Some(CardJob { stage, verb });
        for (state, job, expected) in [
            (
                ArrowState::Outdated,
                None,
                vec![OpenPage, Run(RunUpdate), backup()],
            ),
            (ArrowState::Absent, job(Waiting, Install), only_open()),
            (ArrowState::Removed, job(Downloading, Install), only_open()),
            (
                ArrowState::Installing,
                job(Installing, Install),
                only_open(),
            ),
            (
                ArrowState::Outdated,
                job(Waiting, Update),
                vec![OpenPage, Run(Execute), backup()],
            ),
            (
                ArrowState::Running,
                job(Downloading, Update),
                vec![OpenPage, Run(Stop), Run(Restart), backup()],
            ),
            (
                ArrowState::Ready,
                job(Paused, Switch),
                vec![OpenPage, backup()],
            ),
            (
                ArrowState::Running,
                job(Waiting, Switch),
                vec![OpenPage, Run(Stop), Run(Restart), backup()],
            ),
            (ArrowState::Ready, job(Installing, Update), only_open()),
            (ArrowState::Updating, None, only_open()),
        ] {
            let card = TileInput {
                job,
                host_platform: Some(PLATFORM.into()),
                ..card(RunState::from(state), true)
            };
            let detail = at_core(state);
            assert_eq!(offered(&card, Some(&detail)), expected, "{state:?} {job:?}");
        }
    }

    #[test]
    fn an_arrow_whose_method_runs_is_only_opened_or_stopped() {
        let found = TileInput {
            job: Some(CardJob {
                stage: CardStage::Waiting,
                verb: DownloadVerb::Install,
            }),
            ..card(RunState::Absent, false)
        };
        let backup = || {
            Some(ActiveRun {
                method: "backup".into(),
                ..ActiveRun::default()
            })
        };
        let busy = ArrowDetail {
            active_run: backup(),
            ..at_core(ArrowState::Ready)
        };
        let beside = ArrowDetail {
            side_run: backup(),
            ..at_core(ArrowState::Running)
        };
        let kept = |state| TileInput {
            host_platform: Some(PLATFORM.into()),
            ..card(state, true)
        };
        let unread = TileInput {
            runs_a_method: true,
            ..kept(RunState::Ready)
        };
        let stop = MenuCommand::Run(ArrowActionKind::Stop);
        let only_open = || vec![MenuCommand::OpenPage];
        for (card, detail, expected) in [
            (found, None, only_open()),
            (kept(RunState::Ready), Some(&busy), only_open()),
            (unread, None, only_open()),
            (
                kept(RunState::Running),
                Some(&beside),
                vec![MenuCommand::OpenPage, stop],
            ),
        ] {
            assert_eq!(offered(&card, detail), expected, "{card:?}");
        }
    }
}
