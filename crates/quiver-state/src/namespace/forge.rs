const GITHUB: &str = "github.com";
const GITLAB: &str = "gitlab.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forge {
    GitHub,
    GitLab,
}

impl Forge {
    pub fn before(address: &str) -> Option<(Self, &str)> {
        let (host, rest) = address.split_once('/')?;
        if rest.is_empty() {
            return None;
        }
        let forge = [(GITHUB, Self::GitHub), (GITLAB, Self::GitLab)]
            .into_iter()
            .find(|(name, _)| host.eq_ignore_ascii_case(name));
        forge.map(|(_, forge)| (forge, rest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_whole_first_segment_names_a_forge() {
        use Forge::{GitHub, GitLab};
        for (address, expected) in [
            (
                "github.com/acme/game@stable",
                Some((GitHub, "acme/game@stable")),
            ),
            ("GitHub.com/Acme/Game", Some((GitHub, "Acme/Game"))),
            ("gitlab.com/acme/game@v1", Some((GitLab, "acme/game@v1"))),
            (
                "gitlab.com/acme/tools/game@feat/x",
                Some((GitLab, "acme/tools/game@feat/x")),
            ),
            ("github.com.example.org/acme/game", None),
            ("my-github.com/acme/game", None),
            ("codeberg.org/acme/game", None),
            ("codeberg.org/github.com/game", None),
            ("acme/game", None),
            ("local", None),
            ("github.com", None),
            ("github.com/", None),
        ] {
            assert_eq!(Forge::before(address), expected, "{address}");
        }
    }
}
