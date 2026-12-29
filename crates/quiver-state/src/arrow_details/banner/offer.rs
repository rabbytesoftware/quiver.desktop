use super::main_action::main_action;
use super::methods::{available_methods, has_execute};
use super::{Action, Situation};
use crate::domain::{is_quiver_own_component, ArrowDetail};
use crate::downloads::HostDownloads;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Offer {
    pub main: Option<Action>,
    pub icons: Vec<Action>,
    pub menu: Vec<Action>,
}

impl Offer {
    pub fn of(
        detail: &ArrowDetail,
        downloads: &HostDownloads,
        platform: &str,
    ) -> Self {
        let job = downloads.active_job(&detail.namespace);
        if detail.awaits_state && job.is_none() {
            return Self::default();
        }
        let situation = Situation::of(detail, job);
        let main = main_action(situation, job);
        let is_kept = detail.user_installed || job.is_some();
        let offer = Self {
            icons: icons(situation, main.as_ref(), is_kept),
            menu: menu(situation, detail, platform),
            main,
        };
        let offer = match has_execute(detail, platform) {
            true => offer,
            false => offer.without_start(),
        };
        match is_quiver_own_component(&detail.namespace) {
            true => offer.only_versions(),
            false => offer,
        }
    }

    fn without_start(self) -> Self {
        let starts = |action: &Action| matches!(action, Action::Start | Action::Restart);
        let kept = |actions: Vec<Action>| {
            let kept = actions.into_iter().filter(|action| !starts(action));
            kept.collect()
        };
        Self {
            main: self.main.filter(|action| !starts(action)),
            icons: kept(self.icons),
            menu: kept(self.menu),
        }
    }

    pub fn into_actions(self) -> Vec<Action> {
        let Self { main, icons, menu } = self;
        main.into_iter().chain(icons).chain(menu).collect()
    }

    fn only_versions(self) -> Self {
        let kept = |main| match main {
            Action::Switch { .. } => Some(main),
            other => other.of_a_version(),
        };
        Self {
            main: self.main.and_then(kept),
            ..Self::default()
        }
    }
}

fn icons(
    situation: Situation,
    main: Option<&Action>,
    is_kept: bool,
) -> Vec<Action> {
    let is_installed = matches!(situation, Situation::Installed | Situation::UpdateAvailable);
    let can_start = is_installed && main != Some(&Action::Start);
    let is_at_rest = is_installed || situation == Situation::NotInstalled;
    let can_add = is_at_rest && !is_kept;
    let can_stop = situation == Situation::OpenWithUpdate;
    let offered = [
        (can_start, Action::Start),
        (can_stop, Action::Stop),
        (can_add, Action::AddToLibrary),
    ];
    offered
        .into_iter()
        .filter_map(|(is_offered, action)| is_offered.then_some(action))
        .collect()
}

fn menu(
    situation: Situation,
    detail: &ArrowDetail,
    platform: &str,
) -> Vec<Action> {
    let methods = || {
        available_methods(detail, platform)
            .into_iter()
            .map(Action::Run)
    };
    match situation {
        Situation::Installed | Situation::UpdateAvailable => methods().collect(),
        Situation::Running | Situation::OpenWithUpdate => {
            [Action::Restart].into_iter().chain(methods()).collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::example_game::{game, opened_by_hand, run, with_update, PLATFORM};
    use super::*;
    use crate::domain::ArrowState;

    fn offered(detail: &ArrowDetail) -> Vec<Action> {
        Offer::of(detail, &HostDownloads::default(), PLATFORM).into_actions()
    }

    fn method(name: &str) -> Action {
        Action::Run(name.into())
    }

    #[test]
    fn the_actions_stand_in_the_order_of_the_banner() {
        let ready = ["map", "restore", "wipe"].map(method);
        let beside = ["announce", "backup", "map"].map(method);
        let mut updating = vec![Action::Update, Action::Start];
        updating.extend(ready);
        let mut running = vec![Action::Stop, Action::Restart];
        running.extend(beside);
        assert_eq!(offered(&with_update(ArrowState::Ready)), updating);
        assert_eq!(offered(&game(ArrowState::Running)), running);
    }

    #[test]
    fn what_cannot_start_keeps_everything_but_start_and_restart() {
        for (detail, expected) in [
            (
                with_update(ArrowState::Ready),
                vec![
                    Action::Update,
                    method("map"),
                    method("restore"),
                    method("wipe"),
                ],
            ),
            (
                game(ArrowState::Running),
                vec![
                    Action::Stop,
                    method("announce"),
                    method("backup"),
                    method("map"),
                ],
            ),
        ] {
            let offer = Offer::of(&detail, &HostDownloads::default(), PLATFORM);
            assert_eq!(offer.without_start().into_actions(), expected);
            let mut without_execute = detail;
            without_execute.targets[0].lifecycle.execute = vec![];
            assert_eq!(offered(&without_execute), expected);
        }
    }

    #[test]
    fn an_app_opened_by_hand_takes_its_update_first_and_can_be_stopped() {
        let opened = |detail| ArrowDetail {
            active_run: Some(opened_by_hand()),
            ..detail
        };
        let beside = ["announce", "backup", "map"].map(method);
        let mut running = vec![Action::Stop, Action::Restart];
        running.extend(beside.clone());
        assert_eq!(offered(&opened(game(ArrowState::Running))), running);
        let mut updating = vec![Action::Update, Action::Stop, Action::Restart];
        updating.extend(beside);
        let behind = opened(with_update(ArrowState::Running));
        assert_eq!(offered(&behind), updating);
    }

    #[test]
    fn a_method_at_work_leaves_nothing_and_one_beside_leaves_stop() {
        let working = ArrowDetail {
            active_run: Some(run("wipe")),
            ..game(ArrowState::Ready)
        };
        let beside = ArrowDetail {
            active_run: Some(run("_execute")),
            beside_run: Some(run("backup")),
            ..game(ArrowState::Running)
        };
        assert_eq!(offered(&working), []);
        assert_eq!(offered(&beside), [Action::Stop]);
    }
}
