use super::*;

const LIMITS: Limits = Limits {
    connect: Duration::from_secs(60),
    request: Duration::from_millis(200),
};

async fn failures_at(address: String) -> [Error; 2] {
    let transport = HttpTransport::limited(address, None, LIMITS);
    let whole = transport.request(get("/v0/health")).await;
    let streamed = transport
        .request_stream(get("/v0/health"), LIMITS.request)
        .await;
    [whole.err().unwrap(), streamed.err().unwrap()]
}

#[tokio::test]
async fn a_time_that_is_over_counts_as_unreached_only_before_the_connection_stands() {
    let _serialised = crate::SOCKET_TESTS.lock().await;

    let never_accepts = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let place = never_accepts.local_addr().unwrap();
    for error in failures_at(format!("https://{place}")).await {
        assert!(matches!(error, Error::Connect(_)), "{error:?}");
    }
    for error in failures_at(format!("http://{place}")).await {
        assert!(matches!(error, Error::Protocol(_)), "{error:?}");
    }
}
