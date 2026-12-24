use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};

use super::http::limits::Limits;

pub(crate) const SHORT: Limits = Limits {
    connect: Duration::from_millis(250),
    request: Duration::from_millis(750),
};

pub(crate) async fn drain_request<S: AsyncRead + Unpin>(sock: &mut S) -> Vec<u8> {
    let mut req = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        if let Some(head) = req.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = head + 4;
            if req.len() - head >= announced_body_len(&req[..head]) {
                return req;
            }
        }
        match sock.read(&mut chunk).await {
            Ok(0) | Err(_) => return req,
            Ok(n) => req.extend_from_slice(&chunk[..n]),
        }
    }
}

/// How many body bytes the request's head says follow it — zero when it says
/// nothing, which is what every GET says.
fn announced_body_len(head: &[u8]) -> usize {
    String::from_utf8_lossy(head)
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse().ok())
        .unwrap_or(0)
}
