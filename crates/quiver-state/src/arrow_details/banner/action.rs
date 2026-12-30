use crate::i18n::en::{arrow, arrow_page};
use crate::i18n::Translator;

pub const EXECUTE: &str = "execute";
pub const INSTALL: &str = "install";
pub const UPDATE: &str = "update";
pub const STOP: &str = "stop";
pub const UNINSTALL: &str = "uninstall";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Action {
    Install,
    Reinstall,
    Update,
    Switch { to: String },
    Start,
    Stop,
    Restart,
    AddToLibrary,
    Run(String),
}

impl Action {
    pub fn method(&self) -> Option<&str> {
        match self {
            Self::Install | Self::Reinstall => Some(INSTALL),
            Self::Update => Some(UPDATE),
            Self::Start | Self::Restart => Some(EXECUTE),
            Self::Stop => Some(STOP),
            Self::Run(name) => Some(name),
            Self::Switch { .. } | Self::AddToLibrary => None,
        }
    }

    pub fn installs(&self) -> bool {
        matches!(self, Self::Install | Self::Reinstall)
    }

    pub fn of_a_version(self) -> Option<Self> {
        match self {
            Self::Install | Self::Reinstall => Some(Self::Install),
            Self::Update => Some(Self::Update),
            _ => None,
        }
    }

    pub fn id(&self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Reinstall => "reinstall",
            Self::Update => "update",
            Self::Switch { .. } => "switch",
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
            Self::AddToLibrary => "add-to-library",
            Self::Run(_) => "run",
        }
    }

    pub fn label(
        &self,
        tr: &Translator,
    ) -> String {
        let key = match self {
            Self::Install => arrow::ACTION_INSTALL,
            Self::Reinstall => arrow::ACTION_REINSTALL,
            Self::Update => arrow::ACTION_UPDATE,
            Self::Switch { .. } => arrow_page::downloads::VERB_SWITCH,
            Self::Start => arrow::ACTION_START,
            Self::Stop => arrow::ACTION_STOP,
            Self::Restart => arrow::ACTION_RESTART,
            Self::AddToLibrary => arrow::ACTION_ADD_TO_LIBRARY,
            Self::Run(name) => return name.clone(),
        };
        tr.t(key)
    }
}
