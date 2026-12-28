use crate::i18n::en::arrow_page::{failed_tries as keys, page};
use crate::i18n::Key;

#[derive(Clone, Copy)]
pub(super) enum FailedWork<'a> {
    LastRun,
    Install,
    Update,
    Switch,
    Stop,
    Run(&'a str),
    Uninstall,
}

impl<'a> FailedWork<'a> {
    pub fn lines(self) -> (Key, Key) {
        match self {
            Self::LastRun => (page::RUN_FAILED, page::RUN_FAILED_SHORT),
            Self::Install => (keys::INSTALL, keys::INSTALL_SHORT),
            Self::Update => (keys::UPDATE, keys::UPDATE_SHORT),
            Self::Switch => (keys::SWITCH, keys::SWITCH_SHORT),
            Self::Stop => (keys::STOP, keys::STOP_SHORT),
            Self::Run(_) => (keys::RUN, keys::RUN_SHORT),
            Self::Uninstall => (keys::UNINSTALL, keys::UNINSTALL_SHORT),
        }
    }

    pub fn method(self) -> &'a str {
        match self {
            Self::Run(method) => method,
            _ => "",
        }
    }
}
