use quiver_state::namespace::Forge;
use quiver_ui::{ForgeIcon, HostedText};

pub fn hosted(address: &str) -> HostedText {
    match Forge::before(address) {
        Some((Forge::GitHub, rest)) => HostedText::on(ForgeIcon::GitHub, rest.to_owned()),
        Some((Forge::GitLab, rest)) => HostedText::on(ForgeIcon::GitLab, rest.to_owned()),
        None => address.to_owned().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_stands_for_the_host_and_another_host_is_written_out() {
        for (address, expected) in [
            (
                "github.com/acme/game@stable",
                HostedText::on(ForgeIcon::GitHub, "acme/game@stable"),
            ),
            (
                "gitlab.com/acme/tools/game@v1",
                HostedText::on(ForgeIcon::GitLab, "acme/tools/game@v1"),
            ),
            (
                "codeberg.org/acme/game@v1",
                "codeberg.org/acme/game@v1".into(),
            ),
            ("game", "game".into()),
        ] {
            assert_eq!(hosted(address), expected, "{address}");
        }
    }
}
