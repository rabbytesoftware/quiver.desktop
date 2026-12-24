use crate::i18n::{en::nav, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Destination {
    Home,
    Remote,
}

impl Destination {
    pub fn label(self) -> Key {
        match self {
            Self::Home => nav::HOME,
            Self::Remote => nav::REMOTE,
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Remote => "/settings/remote",
        }
    }
}

pub const DESTINATIONS: [Destination; 2] = [Destination::Home, Destination::Remote];

const HOME_CHILDREN: [&str; 3] = ["/library", "/collections", "/recommended"];

pub fn active_destination(path: &str) -> Option<Destination> {
    if path == "/" || HOME_CHILDREN.iter().any(|base| under(path, base)) {
        return Some(Destination::Home);
    }
    under(path, Destination::Remote.path()).then_some(Destination::Remote)
}

fn under(
    path: &str,
    base: &str,
) -> bool {
    path.strip_prefix(base)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_page_lights_the_tab_it_hangs_from() {
        for (path, expected) in [
            ("/", Some(Destination::Home)),
            ("/library/x", Some(Destination::Home)),
            ("/collections", Some(Destination::Home)),
            ("/recommended", Some(Destination::Home)),
            ("/settings/remote", Some(Destination::Remote)),
            ("/settings/remotes", None),
            ("/settings/engine", None),
            ("/search", None),
            ("/arrow/github.com/a/b", None),
        ] {
            assert_eq!(active_destination(path), expected, "{path}");
        }
    }
}
