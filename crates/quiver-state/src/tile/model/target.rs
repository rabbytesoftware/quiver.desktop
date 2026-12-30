use super::TileInput;
use crate::namespace::at_version;

impl TileInput {
    pub fn target(&self) -> String {
        match self.user_installed {
            true => self.namespace.clone(),
            false => at_version(&self.namespace, &self.version),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_found_arrow_is_installed_at_the_version_its_card_shows() {
        let card = |namespace, version: &str, user_installed| TileInput {
            version: version.into(),
            user_installed,
            ..TileInput::arrow(namespace, "B")
        };
        for (card, expected) in [
            (card("github.com/a/b", "v3", false), "github.com/a/b@v3"),
            (card("github.com/a/b", "", false), "github.com/a/b"),
            (
                card("github.com/a/b@stable", "v3", false),
                "github.com/a/b@stable",
            ),
            (
                card("github.com/a/b@stable", "v3", true),
                "github.com/a/b@stable",
            ),
        ] {
            assert_eq!(card.target(), expected);
        }
    }
}
