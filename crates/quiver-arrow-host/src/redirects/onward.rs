use url::Url;

use crate::message::ArrowResponse;
use crate::uri::daemon_path;

const REDIRECTS: [u16; 5] = [301, 302, 303, 307, 308];
const NAME_CORE_GIVES_AN_ARROW: &str = "http://localhost";
const AFTER_THE_SCHEME: &str = "://";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Onward {
    Stay,
    Inside(String),
    Outside(String),
}

impl Onward {
    pub fn of(
        resp: &ArrowResponse,
        asked: &str,
        namespace: &str,
    ) -> Self {
        let Some(location) = resp
            .headers
            .get("location")
            .filter(|_| REDIRECTS.contains(&resp.status))
        else {
            return Self::Stay;
        };
        let Some(target) = as_the_arrow_means_it(asked, location) else {
            return Self::Stay;
        };
        let page = origin(asked);
        if ![page, NAME_CORE_GIVES_AN_ARROW].contains(&origin(target.as_str())) {
            return Self::Outside(target.into());
        }
        let own = daemon_path(namespace, "/");
        let place = path_and_more(target.as_str());
        let path = below(own.trim_end_matches('/'), place).unwrap_or_else(|| place.to_owned());
        Self::Inside(format!("{page}{path}"))
    }
}

fn below(
    own: &str,
    place: &str,
) -> Option<String> {
    let rest = place.strip_prefix(own)?;
    if rest.starts_with('/') {
        return Some(rest.to_owned());
    }
    let is_the_root = rest.is_empty() || rest.starts_with(['?', '#']);
    is_the_root.then(|| format!("/{rest}"))
}

fn as_the_arrow_means_it(
    asked: &str,
    location: &str,
) -> Option<Url> {
    let page = format!("{NAME_CORE_GIVES_AN_ARROW}{}", path_and_more(asked));
    Url::parse(&page).ok()?.join(location).ok()
}

fn origin(address: &str) -> &str {
    &address[..start_of_path(address)]
}

pub(super) fn path_and_more(address: &str) -> &str {
    &address[start_of_path(address)..]
}

fn start_of_path(address: &str) -> usize {
    let host = address
        .find(AFTER_THE_SCHEME)
        .map_or(0, |at| at + AFTER_THE_SCHEME.len());
    address[host..]
        .find(['/', '?', '#'])
        .map_or(address.len(), |path| host + path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMESPACE: &str = "github.com/user/chat";
    const PAGE: &str = "arrow-app://ab.localhost/a/b?c=1";
    const WINDOWS_PAGE: &str = "http://arrow-app.ab.localhost/a/b";

    fn onward(
        asked: &str,
        status: u16,
        location: &str,
    ) -> Onward {
        let mut resp = ArrowResponse::new(status, Vec::new());
        resp.headers.set("Location", location);
        Onward::of(&resp, asked, NAMESPACE)
    }

    #[test]
    fn a_redirect_inside_the_arrow_keeps_the_page_s_own_address() {
        for (location, wanted) in [
            (
                "/login?next=%2F#top",
                "arrow-app://ab.localhost/login?next=%2F#top",
            ),
            ("c", "arrow-app://ab.localhost/a/c"),
            ("./", "arrow-app://ab.localhost/a/"),
            ("http://localhost/x", "arrow-app://ab.localhost/x"),
            ("arrow-app://ab.localhost/x", "arrow-app://ab.localhost/x"),
            (
                "/v0/ui/github.com%2Fuser%2Fchat",
                "arrow-app://ab.localhost/",
            ),
            (
                "/v0/ui/github.com%2Fuser%2Fchat?y",
                "arrow-app://ab.localhost/?y",
            ),
            (
                "/v0/ui/github.com%2Fuser%2Fchatter",
                "arrow-app://ab.localhost/v0/ui/github.com%2Fuser%2Fchatter",
            ),
            (
                "http://localhost//evil/x",
                "arrow-app://ab.localhost//evil/x",
            ),
            (
                "/v0/ui/github.com%2Fuser%2Fchat//evil/x",
                "arrow-app://ab.localhost//evil/x",
            ),
            (
                "/v0/ui/github.com%2Fuser%2Fchat/x?y",
                "arrow-app://ab.localhost/x?y",
            ),
        ] {
            let wanted = Onward::Inside(wanted.to_owned());
            assert_eq!(onward(PAGE, 302, location), wanted, "{location}");
        }
        assert_eq!(
            onward(WINDOWS_PAGE, 308, "/x"),
            Onward::Inside("http://arrow-app.ab.localhost/x".to_owned())
        );
    }

    #[test]
    fn another_origin_is_outside() {
        for location in [
            "https://example.com/a",
            "http://localhost:3000/",
            "https://localhost/",
            "arrow-app://cd.localhost/",
            "arrow-app://evil/x",
        ] {
            let wanted = Onward::Outside(location.to_owned());
            assert_eq!(onward(PAGE, 302, location), wanted, "{location}");
        }
        for page in [PAGE, WINDOWS_PAGE] {
            for location in ["//evil/x", "\\\\evil/x"] {
                let wanted = Onward::Outside("http://evil/x".to_owned());
                assert_eq!(onward(page, 302, location), wanted, "{page} {location}");
            }
        }
    }

    #[test]
    fn an_answer_that_is_no_redirect_stays() {
        assert_eq!(onward(PAGE, 200, "/x"), Onward::Stay);
        assert_eq!(onward(PAGE, 304, "/x"), Onward::Stay);
        let bare = ArrowResponse::new(302, Vec::new());
        assert_eq!(Onward::of(&bare, PAGE, NAMESPACE), Onward::Stay);
    }
}
