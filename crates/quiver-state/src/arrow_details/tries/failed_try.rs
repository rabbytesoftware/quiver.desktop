use super::{Tried, TryFailure};
use crate::arrow_details::banner::Action;
use crate::i18n::en::arrow_page::failed_tries as keys;
use crate::i18n::{Key, Params, Translator};

const NAME: &str = "name";
const METHOD: &str = "method";

#[derive(Debug, Clone, PartialEq)]
pub struct FailedTry {
    pub arrow: String,
    pub tried: Tried,
    pub failure: TryFailure,
}

fn line_of(action: &Action) -> Key {
    match action {
        Action::Install => keys::INSTALL,
        Action::Reinstall => keys::REINSTALL,
        Action::Update => keys::UPDATE,
        Action::Switch { .. } => keys::SWITCH,
        Action::Start => keys::START,
        Action::Stop => keys::STOP,
        Action::Restart => keys::RESTART,
        Action::AddToLibrary => keys::ADD,
        Action::Run(_) => keys::RUN,
    }
}

impl FailedTry {
    pub fn line(
        &self,
        name: &str,
        tr: &Translator,
    ) -> String {
        let method = match &self.tried {
            Tried::Action(Action::Run(method)) => method.as_str(),
            Tried::Action(_) | Tried::Uninstall | Tried::RemoveFromLibrary => "",
        };
        let key = match &self.tried {
            Tried::Action(action) => line_of(action),
            Tried::Uninstall => keys::UNINSTALL,
            Tried::RemoveFromLibrary => keys::REMOVE,
        };
        tr.t_with(key, &Params::new().with(NAME, name).with(METHOD, method))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Locale;

    #[test]
    fn a_line_says_what_failed_and_for_which_arrow() {
        let tr = Translator::new(Locale::En);
        for (tried, expected) in [
            (Tried::Action(Action::Start), "Couldn't start Game"),
            (
                Tried::Action(Action::Run("backup".into())),
                "Couldn't run backup on Game",
            ),
            (
                Tried::Action(Action::AddToLibrary),
                "Couldn't add Game to your library",
            ),
            (Tried::Uninstall, "Couldn't uninstall Game"),
            (
                Tried::RemoveFromLibrary,
                "Couldn't remove Game from your library",
            ),
        ] {
            let failed = FailedTry {
                arrow: "game@stable".into(),
                tried,
                failure: TryFailure::Refused("no".into()),
            };
            assert_eq!(failed.line("Game", &tr), expected);
        }
    }
}
