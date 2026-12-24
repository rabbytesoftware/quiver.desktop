use crate::csp::harden;
use crate::message::ArrowResponse;

const FOUND: u16 = 200;
const HEAD: &str = "<!doctype html><meta charset=\"utf-8\">";
const EITHER_TONE: &str = "<meta name=\"color-scheme\" content=\"light dark\">";

pub(crate) fn moved_page(address: &str) -> ArrowResponse {
    page(format!("{HEAD}{}", leave_for(address)))
}

pub(crate) fn left_page(site: &str) -> ArrowResponse {
    let shown = escaped(site);
    let link = format!("<a href=\"{shown}\">{shown}</a>");
    page(format!("{HEAD}{EITHER_TONE}{link}{}", leave_for(site)))
}

fn leave_for(address: &str) -> String {
    let target = serde_json::Value::from(address)
        .to_string()
        .replace('<', "\\u003c");
    format!("<script>location.replace({target})</script>")
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

fn page(body: String) -> ArrowResponse {
    let mut resp = ArrowResponse::new(FOUND, body.into_bytes());
    resp.headers.set("content-type", "text/html; charset=utf-8");
    resp.headers.set("cache-control", "no-store");
    harden(&mut resp);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(page: ArrowResponse) -> String {
        String::from_utf8(page.body).unwrap()
    }

    #[test]
    fn the_page_goes_to_the_address_and_leaves_no_trace_in_the_history() {
        assert_eq!(
            body(moved_page("arrow-app://ab.localhost/x?y=1")),
            "<!doctype html><meta charset=\"utf-8\">\
             <script>location.replace(\"arrow-app://ab.localhost/x?y=1\")</script>"
        );
    }

    #[test]
    fn the_page_left_behind_names_the_site() {
        assert_eq!(
            body(left_page("https://example.com/?a=1&b=2")),
            "<!doctype html><meta charset=\"utf-8\">\
             <meta name=\"color-scheme\" content=\"light dark\">\
             <a href=\"https://example.com/?a=1&amp;b=2\">https://example.com/?a=1&amp;b=2</a>\
             <script>location.replace(\"https://example.com/?a=1&b=2\")</script>"
        );
    }

    #[test]
    fn an_address_cannot_end_the_script_or_the_link() {
        let page = body(left_page("mailto:\"</script><script>alert(1)//"));
        assert_eq!(page.matches("<script>").count(), 1);
        assert_eq!(page.matches("</script>").count(), 1);
        assert_eq!(page.matches("</a>").count(), 1);
        assert!(page.contains("href=\"mailto:&quot;&lt;/script>&lt;script>alert(1)//\""));
    }
}
