use gpui::FontWeight;

use crate::pictures::icon_name::IconName;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForgeIcon {
    GitHub,
    GitLab,
}

impl ForgeIcon {
    pub(super) fn beside(
        self,
        weight: FontWeight,
    ) -> IconName {
        let is_bold = weight >= FontWeight::MEDIUM;
        match (self, is_bold) {
            (Self::GitHub, false) => IconName::GithubLogo,
            (Self::GitHub, true) => IconName::GithubLogoBold,
            (Self::GitLab, false) => IconName::GitlabLogo,
            (Self::GitLab, true) => IconName::GitlabLogoBold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_as_bold_as_the_text_beside_it() {
        use ForgeIcon::{GitHub, GitLab};
        for (icon, weight, expected) in [
            (GitHub, FontWeight::NORMAL, IconName::GithubLogo),
            (GitHub, FontWeight::MEDIUM, IconName::GithubLogoBold),
            (GitLab, FontWeight::NORMAL, IconName::GitlabLogo),
            (GitLab, FontWeight::SEMIBOLD, IconName::GitlabLogoBold),
        ] {
            assert_eq!(icon.beside(weight), expected, "{icon:?} {weight:?}");
        }
    }
}
