use super::Seen;

pub(crate) fn ok(body: &str) -> String {
    let length = body.len();
    format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}")
}

pub(crate) fn redirect(
    status: u16,
    to: &str,
) -> String {
    format!("HTTP/1.1 {status} Moved\r\nlocation: {to}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
}

pub(crate) fn moved_to_https(
    status: u16,
    seen: &Seen,
) -> String {
    redirect(status, &format!("https://{}{}", seen.host(), seen.path()))
}
