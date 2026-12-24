use http::header::LOCATION;
use http::{HeaderMap, HeaderValue, StatusCode};
use reqwest::redirect::Policy;
use url::{Position, Url};

use super::{is_https, over_https};
use crate::Error;

const ARROW_PAGES: &str = "/v0/ui/";
const MOST_REDIRECTS: usize = 10;

const MOVES: [StatusCode; 4] = [
    StatusCode::MOVED_PERMANENTLY,
    StatusCode::FOUND,
    StatusCode::TEMPORARY_REDIRECT,
    StatusCode::PERMANENT_REDIRECT,
];

pub(crate) fn same_place_over_https(
    asked: &Url,
    status: StatusCode,
    headers: &HeaderMap,
) -> Option<Url> {
    let target = target_of_a_move(asked, status, headers)?;
    over_https(asked).filter(|secure| *secure == target)
}

pub(super) fn move_to_https(
    core: &str,
    asked: &Url,
    status: StatusCode,
    headers: &HeaderMap,
) -> Option<Error> {
    let core_place = Url::parse(core).ok()?;
    let is_an_arrow_s = is_an_arrow_s(&core_place, asked);
    let has_moved = same_place_over_https(asked, status, headers).is_some();
    if has_moved && !is_an_arrow_s {
        return Some(Error::Moved);
    }
    let target = target_of_a_move(asked, status, headers)?;
    let leads_to_https =
        over_https(asked).is_some() && is_https(target.as_str()) && target.host() == asked.host();
    let may_have_moved = has_moved || (leads_to_https && !is_an_arrow_s);
    may_have_moved.then_some(Error::MayHaveMoved)
}

fn target_of_a_move(
    asked: &Url,
    status: StatusCode,
    headers: &HeaderMap,
) -> Option<Url> {
    if !MOVES.contains(&status) {
        return None;
    }
    let location = headers.get(LOCATION)?.to_str().ok()?;
    asked.join(location).ok()
}

pub(super) fn policy(core: &str) -> Policy {
    let core = Url::parse(core).ok();
    Policy::custom(move |attempt| {
        if attempt.previous().len() > MOST_REDIRECTS {
            return attempt.error("too many redirects");
        }
        let from = attempt.previous().last();
        let is_core_s_own = core.as_ref().zip(from).is_some_and(|(core, from)| {
            !is_an_arrow_s(core, from) && is_same_server(from, attempt.url())
        });
        if is_core_s_own {
            return attempt.follow();
        }
        attempt.stop()
    })
}

pub(super) fn name_places_as_core_does(
    core: &str,
    headers: &mut HeaderMap,
) {
    let own = headers
        .get(LOCATION)
        .and_then(|location| own_place(&Url::parse(core).ok()?, location.to_str().ok()?))
        .and_then(|place| HeaderValue::from_str(&place).ok());
    if let Some(own) = own {
        headers.insert(LOCATION, own);
    }
}

fn own_place(
    core: &Url,
    location: &str,
) -> Option<String> {
    let is_relative = Url::parse(location).is_err() && !location.starts_with('/');
    if is_relative {
        return None;
    }
    let target = core.join(location).ok()?;
    if !is_same_server(core, &target) {
        return None;
    }
    below(core, &target[Position::BeforePath..]).map(str::to_owned)
}

fn is_an_arrow_s(
    core: &Url,
    from: &Url,
) -> bool {
    below(core, from.path()).is_some_and(|path| path.starts_with(ARROW_PAGES))
}

fn is_same_server(
    one: &Url,
    other: &Url,
) -> bool {
    one.origin() == other.origin()
}

fn below<'a>(
    core: &Url,
    path: &'a str,
) -> Option<&'a str> {
    path.strip_prefix(core.path().trim_end_matches('/'))
        .filter(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use http::{Request, Response};
    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::transport::http::HttpTransport;
    use crate::transport::Transport as _;

    async fn redirecting(
        server: &MockServer,
        from: &str,
        to: &str,
    ) {
        Mock::given(path(from))
            .respond_with(ResponseTemplate::new(302).insert_header("location", to))
            .mount(server)
            .await;
    }

    async fn answering(
        server: &MockServer,
        asked: &str,
    ) {
        Mock::given(path(asked))
            .respond_with(ResponseTemplate::new(200))
            .mount(server)
            .await;
    }

    async fn asked(
        core: String,
        path: &str,
    ) -> Response<Vec<u8>> {
        let request = Request::builder()
            .uri(format!("quiver://localhost{path}"))
            .body(Vec::new())
            .unwrap();
        let token = Some("secret".to_owned());
        HttpTransport::new(core, token)
            .request(request)
            .await
            .unwrap()
    }

    fn seen(response: &Response<Vec<u8>>) -> (u16, Option<&str>) {
        let location = response.headers().get(LOCATION);
        let location = location.map(|location| location.to_str().unwrap());
        (response.status().as_u16(), location)
    }

    fn leading_to(location: &str) -> HeaderMap {
        let location = HeaderValue::from_str(location).unwrap();
        HeaderMap::from_iter([(LOCATION, location)])
    }

    #[test]
    fn only_the_same_place_over_https_is_a_move() {
        for (asked, location, wanted) in [
            ("http://h/a", "https://h/a", true),
            ("http://h/a", "https://H:443/a", true),
            ("http://h:80/a", "https://h/a", true),
            ("http://h:8080/a", "https://h:8080/a", true),
            ("http://h/home/a?b=c", "https://h/home/a?b=c", true),
            ("http://h:8080/a", "https://h/a", false),
            ("http://h/a", "https://h:8443/a", false),
            ("http://h/a", "https://h.evil/a", false),
            ("http://h/a", "//evil/a", false),
            ("http://h/a", "http://h/a", false),
            ("http://h/a", "https://h/a/", false),
            ("http://h/a", "https://h/a?to=x", false),
            ("http://h/a", "https://h/login", false),
            ("http://h/home/a", "https://h/a", false),
            ("http://h/a", "https://me:pw@h/a", false),
            ("http://h/a", "/a", false),
            ("https://h/a", "https://h/a", false),
        ] {
            let asked = Url::parse(asked).unwrap();
            let headers = leading_to(location);
            for status in MOVES {
                let secure = same_place_over_https(&asked, status, &headers);
                assert_eq!(secure.is_some(), wanted, "{asked} to {location}");
            }
            let see_other = same_place_over_https(&asked, StatusCode::SEE_OTHER, &headers);
            assert_eq!(see_other, None);
        }
    }

    #[test]
    fn a_redirect_to_https_on_the_same_host_is_no_answer_unless_an_arrow_leads_elsewhere() {
        const MOVED: &str = "the Core moved to https";
        const MAYBE: &str = "the Core redirects to https";
        for (path, location, wanted) in [
            ("/v0/arrow", "https://h/home/v0/arrow", Some(MOVED)),
            ("/v0/arrow", "https://h:8443/home/v0/arrow", Some(MAYBE)),
            ("/v0/arrow", "https://h/login", Some(MAYBE)),
            ("/v0/arrow", "https://other/home/v0/arrow", None),
            ("/v0/arrow", "http://h/login", None),
            ("/v0/ui/chat/a", "https://h/home/v0/ui/chat/a", Some(MAYBE)),
            ("/v0/ui/chat/a", "https://h:8443/", None),
            ("/v0/ui/chat/a", "https://h/home/v0/ui/chat/b", None),
        ] {
            let core = "http://h/home";
            let asked = Url::parse(&format!("{core}{path}")).unwrap();
            let status = StatusCode::FOUND;
            let error = move_to_https(core, &asked, status, &leading_to(location));
            let said = error.map(|error| error.to_string());
            assert_eq!(said.as_deref(), wanted, "{path} to {location}");
        }
    }

    #[tokio::test]
    async fn an_arrow_s_redirect_is_handed_on_and_core_s_own_is_followed() {
        let server = MockServer::start().await;
        redirecting(&server, "/v0/ui/chat/a", "/v0/arrow").await;
        redirecting(&server, "/v0/arrow/", "/v0/arrow").await;
        answering(&server, "/v0/arrow").await;
        let arrow = asked(server.uri(), "/v0/ui/chat/a").await;
        assert_eq!(seen(&arrow), (302, Some("/v0/arrow")));
        let core = asked(server.uri(), "/v0/arrow/").await;
        assert_eq!(seen(&core), (200, None));
    }

    #[tokio::test]
    async fn a_core_that_redirects_for_ever_is_asked_11_times() {
        let server = MockServer::start().await;
        redirecting(&server, "/v0/round", "/v0/round").await;
        let request = Request::builder()
            .uri("quiver://localhost/v0/round")
            .body(Vec::new())
            .unwrap();
        let endless = HttpTransport::new(server.uri(), None)
            .request(request)
            .await;
        assert!(endless.is_err());
        let asked = server.received_requests().await.unwrap();
        assert_eq!(asked.len(), MOST_REDIRECTS + 1);
    }

    #[tokio::test]
    async fn no_redirect_reaches_another_server_even_under_the_same_path() {
        let (server, other) = (MockServer::start().await, MockServer::start().await);
        for from in ["/v0/ui/chat/a", "/v0/arrow"] {
            let to = format!("{}{from}", other.uri());
            redirecting(&server, from, &to).await;
            answering(&other, from).await;
            let response = asked(server.uri(), from).await;
            assert_eq!(seen(&response), (302, Some(to.as_str())));
        }
        assert_eq!(other.received_requests().await.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn a_core_under_a_path_names_its_places_without_it() {
        let server = MockServer::start().await;
        let core = format!("{}/home/core", server.uri());
        let absolute = format!("{core}/v0/ui/chat/x?y=1");
        let beside = format!("{}/login", server.uri());
        for (from, to, wanted) in [
            ("a", "/home/core/v0/ui/chat/x", "/v0/ui/chat/x"),
            ("b", absolute.as_str(), "/v0/ui/chat/x?y=1"),
            ("c", "/login", "/login"),
            ("d", "login", "login"),
            ("e", "//evil/x", "//evil/x"),
            ("f", beside.as_str(), beside.as_str()),
        ] {
            redirecting(&server, &format!("/home/core/v0/ui/chat/{from}"), to).await;
            let response = asked(core.clone(), &format!("/v0/ui/chat/{from}")).await;
            assert_eq!(seen(&response), (302, Some(wanted)), "{to}");
        }
    }
}
