use reqwest::redirect::Policy;
use reqwest::Url;

const ARROW_PAGES: &str = "/v0/ui/";
const MOST_REDIRECTS: usize = 10;

pub(super) fn policy() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() > MOST_REDIRECTS {
            return attempt.error("too many redirects");
        }
        let from = attempt.previous().last();
        if from.is_some_and(|from| is_an_arrow_s(from, attempt.url())) {
            return attempt.stop();
        }
        attempt.follow()
    })
}

fn is_an_arrow_s(
    from: &Url,
    to: &Url,
) -> bool {
    from.path().starts_with(ARROW_PAGES) && from.path() != to.path()
}

#[cfg(test)]
mod tests {
    use http::Request;
    use wiremock::matchers::path;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use crate::transport::http::HttpTransport;
    use crate::transport::Transport as _;

    async fn status_of(
        server: &MockServer,
        asked: &str,
    ) -> u16 {
        let request = Request::builder()
            .uri(format!("quiver://localhost{asked}"))
            .body(Vec::new())
            .unwrap();
        HttpTransport::new(server.uri(), None)
            .request(request)
            .await
            .unwrap()
            .status()
            .as_u16()
    }

    #[tokio::test]
    async fn an_arrow_s_redirect_is_handed_on_and_core_s_own_is_followed() {
        let server = MockServer::start().await;
        for from in ["/v0/ui/chat/a", "/v0/arrow/"] {
            Mock::given(path(from))
                .respond_with(ResponseTemplate::new(302).insert_header("location", "/v0/arrow"))
                .mount(&server)
                .await;
        }
        Mock::given(path("/v0/arrow"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        assert_eq!(status_of(&server, "/v0/ui/chat/a").await, 302);
        assert_eq!(status_of(&server, "/v0/arrow/").await, 200);
    }
}
