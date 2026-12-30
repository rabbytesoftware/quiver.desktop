use crate::pictures::icon_name::IconName;
use crate::text::hosted::drawing::Drawing;

const GITHUB: Drawing = Drawing {
    left: 0.0,
    top: 24.0,
    width: 216.0,
    height: 216.0,
};
const GITLAB: Drawing = Drawing {
    left: 24.0,
    top: 32.0,
    width: 208.0,
    height: 200.0,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeIcon {
    GitHub,
    GitLab,
}

impl ForgeIcon {
    pub(super) fn name(self) -> IconName {
        match self {
            Self::GitHub => IconName::GithubLogo,
            Self::GitLab => IconName::GitlabLogo,
        }
    }

    pub(super) fn drawing(self) -> Drawing {
        match self {
            Self::GitHub => GITHUB,
            Self::GitLab => GITLAB,
        }
    }
}
