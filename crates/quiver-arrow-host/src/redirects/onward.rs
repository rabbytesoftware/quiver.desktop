use url::Url;

use crate::message::ArrowResponse;
use crate::uri::daemon_path;

const REDIRECTS: [u16; 5] = [301, 302, 303, 307, 308];
const NAME_CORE_GIVES_AN_ARROW: &str = "http://localhost";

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
        let Ok(page) = Url::parse(asked) else {
            return Self::Stay;
        };
        let Ok(target) = page.join(location) else {
            return Self::Stay;
        };
        if !is_the_arrow(&target, &page) {
            return Self::Outside(target.into());
        }
        let rest = path_and_more(&target);
        let own = daemon_path(namespace, "/");
        let path = rest
            .strip_prefix(own.trim_end_matches('/'))
            .filter(|rest| rest.starts_with('/'))
            .unwrap_or(rest);
        page.join(path)
            .map_or(Self::Stay, |next| Self::Inside(next.into()))
    }
}

fn is_the_arrow(
    target: &Url,
    page: &Url,
) -> bool {
    origin(target) == origin(page) || origin(target) == NAME_CORE_GIVES_AN_ARROW
}

fn origin(url: &Url) -> &str {
    &url[..url::Position::BeforePath]
}

fn path_and_more(url: &Url) -> &str {
    &url[url::Position::BeforePath..]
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
        assert_eq!(
            onward(PAGE, 302, "//evil/x"),
            Onward::Outside("arrow-app://evil/x".to_owned())
        );
    }

    #[test]
    fn an_answer_that_is_no_redirect_stays() {
        assert_eq!(onward(PAGE, 200, "/x"), Onward::Stay);
        assert_eq!(onward(PAGE, 304, "/x"), Onward::Stay);
        let bare = ArrowResponse::new(302, Vec::new());
        assert_eq!(Onward::of(&bare, PAGE, NAMESPACE), Onward::Stay);
    }
}
