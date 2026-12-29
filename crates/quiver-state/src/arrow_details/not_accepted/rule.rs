use serde::Deserialize;

use crate::i18n::en::arrow_page::misfits;
use crate::i18n::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    OtherParent,
    UnknownExtensionType,
    VariablesNotAllowed,
    PortsNotAllowed,
    DependenciesNotAllowed,
    ExposeNotAllowed,
    ExtensionsNotAllowed,
    MethodNotAllowed,
    StepNotAllowed,
    ElevatedNotAllowed,
    UiNotAllowed,
    OutsideFolder,
    ReleaseNotPlain,
}

impl Rule {
    pub(super) fn label(self) -> Key {
        match self {
            Self::OtherParent => misfits::OTHER_PARENT,
            Self::UnknownExtensionType => misfits::UNKNOWN_TYPE,
            Self::VariablesNotAllowed => misfits::VARIABLES,
            Self::PortsNotAllowed => misfits::PORTS,
            Self::DependenciesNotAllowed => misfits::DEPENDENCIES,
            Self::ExposeNotAllowed => misfits::COMMANDS,
            Self::ExtensionsNotAllowed => misfits::EXTENSIONS,
            Self::MethodNotAllowed => misfits::METHOD,
            Self::StepNotAllowed => misfits::STEP,
            Self::ElevatedNotAllowed => misfits::ELEVATED,
            Self::UiNotAllowed => misfits::INTERFACE,
            Self::OutsideFolder => misfits::OUTSIDE,
            Self::ReleaseNotPlain => misfits::RELEASE,
        }
    }
}
