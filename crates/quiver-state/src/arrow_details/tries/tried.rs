use crate::arrow_details::banner::{Action, UNINSTALL};
use crate::domain::ArrowDetail;
use crate::i18n::en::arrow_page::failed_tries as keys;
use crate::i18n::{Key, Params, Translator};

const NAME: &str = "name";
const METHOD: &str = "method";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Tried {
    Action(Action),
    Uninstall,
    RemoveFromLibrary,
}

fn lines_of(action: &Action) -> (Key, Key) {
    match action {
        Action::Install => (keys::INSTALL, keys::INSTALL_SHORT),
        Action::Reinstall => (keys::REINSTALL, keys::REINSTALL_SHORT),
        Action::Update => (keys::UPDATE, keys::UPDATE_SHORT),
        Action::Switch { .. } => (keys::SWITCH, keys::SWITCH_SHORT),
        Action::Start => (keys::START, keys::START_SHORT),
        Action::Stop => (keys::STOP, keys::STOP_SHORT),
        Action::Restart => (keys::RESTART, keys::RESTART_SHORT),
        Action::AddToLibrary => (keys::ADD, keys::ADD_SHORT),
        Action::Run(_) => (keys::RUN, keys::RUN_SHORT),
    }
}

impl Tried {
    fn lines(&self) -> (Key, Key) {
        match self {
            Self::Action(action) => lines_of(action),
            Self::Uninstall => (keys::UNINSTALL, keys::UNINSTALL_SHORT),
            Self::RemoveFromLibrary => (keys::REMOVE, keys::REMOVE_SHORT),
        }
    }

    fn named(&self) -> Params {
        let method = match self {
            Self::Action(Action::Run(method)) => method.as_str(),
            Self::Action(_) | Self::Uninstall | Self::RemoveFromLibrary => "",
        };
        Params::new().with(METHOD, method)
    }

    pub fn failed_line(
        &self,
        name: &str,
        tr: &Translator,
    ) -> String {
        tr.t_with(self.lines().0, &self.named().with(NAME, name))
    }

    pub fn short_line(
        &self,
        tr: &Translator,
    ) -> String {
        tr.t_with(self.lines().1, &self.named())
    }

    pub(super) fn sends(&self) -> Self {
        match self {
            Self::Action(Action::Restart) => Self::Action(Action::Start),
            Self::Action(Action::Reinstall) => Self::Action(Action::Install),
            other => other.clone(),
        }
    }

    fn method(&self) -> Option<&str> {
        match self {
            Self::Action(Action::Restart) | Self::RemoveFromLibrary => None,
            Self::Action(action) => action.method(),
            Self::Uninstall => Some(UNINSTALL),
        }
    }

    pub fn is_running_in(
        &self,
        detail: &ArrowDetail,
    ) -> bool {
        let runs = [&detail.active_run, &detail.side_run];
        self.method().is_some_and(|method| {
            runs.into_iter()
                .flatten()
                .any(|run| run.method_name() == method)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ActiveRun;
    use crate::i18n::Locale;

    fn run(method: &str) -> Option<ActiveRun> {
        Some(ActiveRun {
            method: method.into(),
            ..ActiveRun::default()
        })
    }

    #[test]
    fn a_method_that_runs_already_is_known_whatever_run_it_is() {
        let detail = ArrowDetail {
            active_run: run("_execute"),
            side_run: run("backup"),
            ..ArrowDetail::default()
        };
        for (tried, expected) in [
            (Tried::Action(Action::Start), true),
            (Tried::Action(Action::Run("backup".into())), true),
            (Tried::Action(Action::Run("restore".into())), false),
            (Tried::Action(Action::Restart), false),
            (Tried::Action(Action::Stop), false),
            (Tried::Action(Action::AddToLibrary), false),
            (Tried::Uninstall, false),
            (Tried::RemoveFromLibrary, false),
        ] {
            assert_eq!(tried.is_running_in(&detail), expected, "{tried:?}");
        }
    }

    #[test]
    fn a_line_says_what_failed_and_the_whole_one_for_which_arrow() {
        let tr = Translator::new(Locale::En);
        for (tried, whole, short) in [
            (
                Tried::Action(Action::Start),
                "Couldn't start Game",
                "Couldn't start",
            ),
            (
                Tried::Action(Action::Run("backup".into())),
                "Couldn't run backup on Game",
                "Couldn't run backup",
            ),
            (
                Tried::Action(Action::AddToLibrary),
                "Couldn't add Game to your library",
                "Couldn't add to your library",
            ),
            (
                Tried::Uninstall,
                "Couldn't uninstall Game",
                "Couldn't uninstall",
            ),
            (
                Tried::RemoveFromLibrary,
                "Couldn't remove Game from your library",
                "Couldn't remove from your library",
            ),
        ] {
            let lines = (tried.failed_line("Game", &tr), tried.short_line(&tr));
            assert_eq!(lines, (whole.into(), short.into()));
        }
    }
}
