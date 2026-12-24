use std::error::Error as _;
use std::iter::successors;
use std::time::Duration;

use http::header::LOCATION;
use http::StatusCode;
use reqwest::redirect::Policy;
use reqwest::Response;
use url::Url;

use crate::transport::http::{web_address, web_client};
use crate::{Error, Result};

const HEALTH: &str = "/v0/health";
const PLAIN: &str = "http";
const SECURE: &str = "https";
const ANSWERS_WITHIN: Duration = Duration::from_secs(10);
const MOVES: [StatusCode; 4] = [
    StatusCode::MOVED_PERMANENTLY,
    StatusCode::FOUND,
    StatusCode::TEMPORARY_REDIRECT,
    StatusCode::PERMANENT_REDIRECT,
];

pub(crate) async fn settled_address(address: &str) -> Result<String> {
    let address = address.trim_end_matches('/');
    let asked = health_of(address)?;
    if asked.scheme() == SECURE {
        return Ok(address.to_owned());
    }
    settle(address, &asked)
        .await
        .inspect_err(|error| log::warn!("[remote] nothing secret was sent: {error}"))
}

async fn settle(
    address: &str,
    asked: &Url,
) -> Result<String> {
    let answer = ask(asked).await?;
    if answer.status().is_success() {
        return Ok(address.to_owned());
    }
    let secure = place_after(asked, &answer).ok_or_else(|| refused(asked, &answer))?;
    let answer = ask(&secure).await?;
    if !answer.status().is_success() {
        return Err(refused(&secure, &answer));
    }
    log::info!("[remote] {asked} moved to {secure}");
    let secure = secure.as_str();
    Ok(secure.strip_suffix(HEALTH).unwrap_or(secure).to_owned())
}

fn health_of(address: &str) -> Result<Url> {
    let health = format!("{}{HEALTH}", web_address(address));
    let mut health = Url::parse(&health).map_err(|error| Error::Health(error.to_string()))?;
    health.set_username("").ok();
    health.set_password(None).ok();
    Ok(health)
}

async fn ask(place: &Url) -> Result<Response> {
    let client = web_client()
        .redirect(Policy::none())
        .timeout(ANSWERS_WITHIN)
        .build()
        .map_err(|error| failed(&error))?;
    let answer = client.get(place.clone()).send().await;
    answer.map_err(|error| failed(&error))
}

fn place_after(
    asked: &Url,
    answer: &Response,
) -> Option<Url> {
    if !MOVES.contains(&answer.status()) {
        return None;
    }
    let location = answer.headers().get(LOCATION)?.to_str().ok()?;
    secured(asked, location)
}

fn secured(
    asked: &Url,
    location: &str,
) -> Option<Url> {
    if asked.scheme() != PLAIN {
        return None;
    }
    let mut secure = asked.clone();
    secure.set_scheme(SECURE).ok()?;
    let named = asked.join(location).ok()?;
    (named == secure).then_some(secure)
}

fn refused(
    asked: &Url,
    answer: &Response,
) -> Error {
    Error::Health(format!("{asked} answered with {}", answer.status()))
}

fn failed(error: &reqwest::Error) -> Error {
    let below = successors(error.source(), |&error| error.source());
    let below: Vec<String> = below.map(ToString::to_string).collect();
    Error::Health(format!("{error}: {}", below.join(": ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::two_way_core::{moved_to_https, ok, redirect, Seen, TwoWayCore};
    use crate::transport::http::test_authority::{TestAuthority, KNOWN};

    fn asked_for(seen: &[Seen]) -> Vec<(&str, &str)> {
        seen.iter().map(|seen| (seen.scheme, seen.path())).collect()
    }

    #[test]
    fn only_the_same_place_over_https_is_a_move() {
        for (address, location, wanted) in [
            ("http://h", "https://h/v0/health", true),
            ("http://h", "https://H:443/v0/health", true),
            ("http://h:80", "https://h/v0/health", true),
            ("http://h:8080", "https://h:8080/v0/health", true),
            ("tcp://h:8080", "https://h:8080/v0/health", true),
            ("http://h/home", "https://h/home/v0/health", true),
            ("http://h:8080", "https://h/v0/health", false),
            ("http://h", "https://h:8443/v0/health", false),
            ("http://h", "https://h.evil/v0/health", false),
            ("http://h", "//evil/v0/health", false),
            ("http://h", "http://h/v0/health", false),
            ("http://h", "https://h/v0/health/", false),
            ("http://h", "https://h/v0/health?to=x", false),
            ("http://h", "https://h/login", false),
            ("http://h/home", "https://h/v0/health", false),
            ("http://h", "https://me:pw@h/v0/health", false),
            ("http://h", "/v0/health", false),
        ] {
            let asked = health_of(address).unwrap();
            let is_a_move = secured(&asked, location).is_some();
            assert_eq!(is_a_move, wanted, "{address} to {location}");
        }
    }

    #[tokio::test]
    async fn each_kind_of_redirect_to_https_is_taken_once() {
        let _serialised = crate::FD_TESTS.lock().await;
        for status in [301, 302, 307, 308] {
            let core = TwoWayCore::start(&KNOWN, move |seen| match seen.scheme {
                PLAIN => moved_to_https(status, seen),
                _ => ok("{}"),
            })
            .await;
            let settled = settled_address(&format!("{}/", core.address(PLAIN))).await;
            assert_eq!(settled.unwrap(), core.address(SECURE));
            let seen = core.seen();
            assert_eq!(asked_for(&seen), [(PLAIN, HEALTH), (SECURE, HEALTH)]);
        }
    }

    #[tokio::test]
    async fn a_core_that_answers_over_http_stays_there_and_https_is_never_tried() {
        let _serialised = crate::FD_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let plain = core.address(PLAIN);
        assert_eq!(settled_address(&plain).await.unwrap(), plain);
        assert_eq!(asked_for(&core.seen()), [(PLAIN, HEALTH)]);
    }

    #[tokio::test]
    async fn an_https_address_is_settled_without_a_question() {
        let _serialised = crate::FD_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let secure = core.address(SECURE);
        assert_eq!(settled_address(&secure).await.unwrap(), secure);
        assert_eq!(asked_for(&core.seen()), []);
    }

    #[tokio::test]
    async fn a_name_and_password_in_the_address_are_not_sent() {
        let _serialised = crate::FD_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let address = core.address(PLAIN).replace("://", "://me:pw@");
        assert_eq!(settled_address(&address).await.unwrap(), address);
        assert!(!core.seen()[0].has("authorization"));
    }

    #[tokio::test]
    async fn an_address_that_leads_nowhere_safe_is_never_settled() {
        let _serialised = crate::FD_TESTS.lock().await;
        let answers: [fn(&Seen) -> String; 4] = [
            |_| redirect(302, "https://example.invalid/v0/health"),
            |seen| moved_to_https(303, seen),
            |_| "HTTP/1.1 503 Busy\r\ncontent-length: 0\r\n\r\n".to_owned(),
            |seen| match seen.scheme {
                PLAIN => moved_to_https(301, seen),
                _ => redirect(302, &format!("http://{}{HEALTH}", seen.host())),
            },
        ];
        for answer in answers {
            let core = TwoWayCore::start(&KNOWN, answer).await;
            let settled = settled_address(&core.address(PLAIN)).await;
            assert!(matches!(settled, Err(Error::Health(_))), "{settled:?}");
        }
    }

    #[tokio::test]
    async fn a_certificate_nobody_vouches_for_ends_it() {
        let _serialised = crate::FD_TESTS.lock().await;
        let stranger = TestAuthority::new();
        let core = TwoWayCore::start(&stranger, |seen| moved_to_https(301, seen)).await;
        let settled = settled_address(&core.address(PLAIN)).await;
        assert!(matches!(settled, Err(Error::Health(_))), "{settled:?}");
        assert_eq!(asked_for(&core.seen()), [(PLAIN, HEALTH)]);
    }
}
