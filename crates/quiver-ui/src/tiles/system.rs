use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;

const WINDOWS_SHARE: f32 = 0.88;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Linux,
    MacOs,
    Windows,
}

impl System {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Linux => "Linux",
            Self::MacOs => "macOS",
            Self::Windows => "Windows",
        }
    }

    pub fn icon(
        self,
        size: f32,
    ) -> Icon {
        match self {
            Self::Linux => Icon::new(IconName::OsLinux).size(size),
            Self::MacOs => Icon::new(IconName::OsApple).size(size),
            Self::Windows => Icon::new(IconName::OsWindows).size(size * WINDOWS_SHARE),
        }
    }
}
