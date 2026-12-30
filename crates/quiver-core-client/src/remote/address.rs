use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::Response;
use url::Url;

use super::HttpsOnly;
use crate::transport::http::redirects::same_place_over_https;
use crate::transport::http::{failure, is_https, named, over_https, web_address, web_client};
use crate::{Error, Result};

const HEALTH: &str = "/v0/health";
const VERSIONS: &str = "/versions";
const ANSWERS_WITHIN: Duration = Duration::from_secs(10);

pub(crate) async fn checked_address(
    address: &str,
    https_only: &HttpsOnly,
) -> Result<String> {
    match settled_address(address, https_only).await {
        Ok(settled) => Ok(settled),
        Err(error) => Err(named(error).await),
    }
}

pub(crate) async fn settled_address(
    address: &str,
    https_only: &HttpsOnly,
) -> Result<String> {
    let address = address.trim_end_matches('/');
    if is_https(&web_address(address)) {
        return Ok(address.to_owned());
    }
    let stays = !https_only.holds(address) && stays_on_http(address).await?;
    if stays && !https_only.holds(address) {
        return Ok(address.to_owned());
    }
    https_only.learn(address);
    address_over_https(address).await
}

async fn stays_on_http(address: &str) -> Result<bool> {
    let health = ask(place(address, HEALTH)?).await?;
    if has_moved(&health) {
        return Ok(false);
    }
    must_be_well(&health)?;
    let versions = ask(place(address, VERSIONS)?).await?;
    Ok(!has_moved(&versions))
}

pub(crate) async fn address_over_https(address: &str) -> Result<String> {
    let secure = over_https(&place(address, HEALTH)?)
        .ok_or_else(|| Error::Health("only an http address can move to https".into()))?;
    let answer = ask(secure.clone()).await;
    if let Err(reason) = answer.and_then(|answer| must_be_well(&answer)) {
        return Err(Error::OnlyOverHttps {
            host: secure.host_str().unwrap_or_default().to_owned(),
            reason: Box::new(reason),
        });
    }
    let secure = secure.as_str();
    Ok(secure.strip_suffix(HEALTH).unwrap_or(secure).to_owned())
}

fn place(
    address: &str,
    path: &str,
) -> Result<Url> {
    let place = format!("{}{path}", web_address(address));
    let mut place = Url::parse(&place).map_err(|error| Error::Health(error.to_string()))?;
    place.set_username("").ok();
    place.set_password(None).ok();
    Ok(place)
}

async fn ask(place: Url) -> Result<Response> {
    let client = web_client()
        .redirect(Policy::none())
        .timeout(ANSWERS_WITHIN)
        .build()
        .map_err(|error| Error::Health(error.to_string()))?;
    client.get(place).send().await.map_err(failure)
}

fn has_moved(answer: &Response) -> bool {
    same_place_over_https(answer.url(), answer.status(), answer.headers()).is_some()
}

fn must_be_well(answer: &Response) -> Result<()> {
    if answer.status().is_success() {
        return Ok(());
    }
    let status = answer.status();
    Err(Error::Health(format!("the health check answered {status}")))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::remote::testing::{moved_to_https, ok, redirect, Seen, TwoWayCore};
    use crate::transport::http::test_authority::{TestAuthority, KNOWN};

    const PLAIN: &str = "http";
    const SECURE: &str = "https";

    fn asked_for(seen: &[Seen]) -> Vec<(&str, &str)> {
        seen.iter().map(|seen| (seen.scheme, seen.path())).collect()
    }

    #[tokio::test]
    async fn each_kind_of_redirect_to_https_is_taken_once() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        for status in [301, 302, 307, 308] {
            let core = TwoWayCore::start(&KNOWN, move |seen| match seen.scheme {
                PLAIN => moved_to_https(status, seen),
                _ => ok("{}"),
            })
            .await;
            let settled =
                settled_address(&format!("{}/", core.address(PLAIN)), &HttpsOnly::default()).await;
            assert_eq!(settled.unwrap(), core.address(SECURE));
            let seen = core.seen();
            assert_eq!(asked_for(&seen), [(PLAIN, HEALTH), (SECURE, HEALTH)]);
        }
    }

    #[tokio::test]
    async fn a_core_that_answers_over_http_stays_there_and_https_is_never_tried() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let plain = core.address(PLAIN);
        assert_eq!(
            settled_address(&plain, &HttpsOnly::default())
                .await
                .unwrap(),
            plain
        );
        let wanted = [(PLAIN, HEALTH), (PLAIN, VERSIONS)];
        assert_eq!(asked_for(&core.seen()), wanted);
    }

    #[tokio::test]
    async fn a_proxy_that_redirects_everything_but_health_has_moved() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |seen| match (seen.scheme, seen.path()) {
            (PLAIN, VERSIONS) => moved_to_https(301, seen),
            _ => ok("{}"),
        })
        .await;
        let settled = settled_address(&core.address(PLAIN), &HttpsOnly::default()).await;
        assert_eq!(settled.unwrap(), core.address(SECURE));
        let wanted = [(PLAIN, HEALTH), (PLAIN, VERSIONS), (SECURE, HEALTH)];
        assert_eq!(asked_for(&core.seen()), wanted);
    }

    #[tokio::test]
    async fn any_other_answer_about_the_versions_leaves_the_core_on_http() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let answers: [fn(&Seen) -> String; 5] = [
            |_| redirect(302, "https://example.invalid/versions"),
            |_| redirect(302, "/v0/health"),
            |seen| moved_to_https(303, seen),
            |_| "HTTP/1.1 401 Unauthorized\r\ncontent-length: 0\r\n\r\n".to_owned(),
            |_| "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n".to_owned(),
        ];
        for answer in answers {
            let core = TwoWayCore::start(&KNOWN, move |seen| match seen.path() {
                VERSIONS => answer(seen),
                _ => ok("{}"),
            })
            .await;
            let plain = core.address(PLAIN);
            assert_eq!(
                settled_address(&plain, &HttpsOnly::default())
                    .await
                    .unwrap(),
                plain
            );
        }
    }

    #[tokio::test]
    async fn a_core_that_says_nothing_about_its_versions_is_not_settled() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |seen| match seen.path() {
            VERSIONS => String::new(),
            _ => ok("{}"),
        })
        .await;
        assert!(settled_address(&core.address(PLAIN), &HttpsOnly::default())
            .await
            .is_err());
    }

    #[tokio::test]
    async fn an_https_address_is_settled_without_a_question() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let secure = core.address(SECURE);
        assert_eq!(
            settled_address(&secure, &HttpsOnly::default())
                .await
                .unwrap(),
            secure
        );
        let shouted = secure.replace(SECURE, "HTTPS");
        assert_eq!(
            settled_address(&shouted, &HttpsOnly::default())
                .await
                .unwrap(),
            shouted
        );
        assert_eq!(asked_for(&core.seen()), []);
    }

    #[tokio::test]
    async fn a_name_and_password_in_the_address_are_not_sent() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |_| ok("{}")).await;
        let address = core.address(PLAIN).replace("://", "://me:pw@");
        assert_eq!(
            settled_address(&address, &HttpsOnly::default())
                .await
                .unwrap(),
            address
        );
        let names_someone = |seen: &Seen| seen.has("authorization");
        assert_eq!(
            core.seen().iter().map(names_someone).collect::<Vec<_>>(),
            [false; 2]
        );
    }

    #[tokio::test]
    async fn an_address_that_leads_nowhere_safe_is_never_settled() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let answers: [fn(&Seen) -> String; 3] = [
            |_| redirect(302, "https://example.invalid/v0/health"),
            |seen| moved_to_https(303, seen),
            |_| "HTTP/1.1 503 Busy\r\ncontent-length: 0\r\n\r\n".to_owned(),
        ];
        for answer in answers {
            let core = TwoWayCore::start(&KNOWN, answer).await;
            let settled = settled_address(&core.address(PLAIN), &HttpsOnly::default()).await;
            assert!(matches!(settled, Err(Error::Health(_))), "{settled:?}");
        }
    }

    #[tokio::test]
    async fn a_server_that_led_to_https_once_is_never_asked_over_http_again() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let core = TwoWayCore::start(&KNOWN, |seen| match seen.scheme {
            PLAIN => moved_to_https(301, seen),
            _ => redirect(302, &format!("http://{}{HEALTH}", seen.host())),
        })
        .await;
        let https_only = HttpsOnly::default();
        let address = core.address(PLAIN);
        for path in ["", "/another"] {
            let settled = settled_address(&format!("{address}{path}"), &https_only).await;
            assert_eq!(
                settled.unwrap_err().to_string(),
                "the Core redirects to https, where none answers: \
                 the health check answered 302 Found"
            );
        }
        let wanted = [
            (PLAIN, HEALTH),
            (SECURE, HEALTH),
            (SECURE, "/another/v0/health"),
        ];
        assert_eq!(asked_for(&core.seen()), wanted);
    }

    #[tokio::test]
    async fn what_is_learnt_while_an_address_is_asked_about_counts_for_it() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let https_only = Arc::new(HttpsOnly::default());
        let learning = Arc::clone(&https_only);
        let core = TwoWayCore::start(&KNOWN, move |seen| {
            learning.learn(&format!("http://{}", seen.host()));
            ok("{}")
        })
        .await;
        let settled = settled_address(&core.address(PLAIN), &https_only).await;
        assert_eq!(settled.unwrap(), core.address(SECURE));
    }

    #[tokio::test]
    async fn a_certificate_nobody_vouches_for_ends_it() {
        let _serialised = crate::SOCKET_TESTS.lock().await;
        let stranger = TestAuthority::new();
        let core = TwoWayCore::start(&stranger, |seen| moved_to_https(301, seen)).await;
        let settled = checked_address(&core.address(PLAIN), &HttpsOnly::default()).await;
        assert!(matches!(settled, Err(Error::Certificate { host }) if host == "127.0.0.1"));
        assert_eq!(asked_for(&core.seen()), [(PLAIN, HEALTH)]);
    }
}
