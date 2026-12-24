use crate::csp::harden;
use crate::message::ArrowResponse;

const FOUND: u16 = 200;

pub(crate) fn moved_page(address: &str) -> ArrowResponse {
    let target = serde_json::Value::from(address)
        .to_string()
        .replace('<', "\\u003c");
    let body = format!(
        "<!doctype html><meta charset=\"utf-8\"><script>location.replace({target})</script>"
    );
    let mut resp = ArrowResponse::new(FOUND, body.into_bytes());
    resp.headers.set("content-type", "text/html; charset=utf-8");
    resp.headers.set("cache-control", "no-store");
    harden(&mut resp);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(address: &str) -> String {
        String::from_utf8(moved_page(address).body).unwrap()
    }

    #[test]
    fn the_page_goes_to_the_address_and_leaves_no_trace_in_the_history() {
        assert_eq!(
            body("arrow-app://ab.localhost/x?y=1"),
            "<!doctype html><meta charset=\"utf-8\">\
             <script>location.replace(\"arrow-app://ab.localhost/x?y=1\")</script>"
        );
    }

    #[test]
    fn an_address_cannot_end_the_script() {
        let page = body("mailto:\"</script><script>alert(1)//");
        assert_eq!(page.matches("</script>").count(), 1);
        assert!(page.contains("(\"mailto:\\\"\\u003c/script>\\u003cscript>alert(1)//\")"));
    }
}
