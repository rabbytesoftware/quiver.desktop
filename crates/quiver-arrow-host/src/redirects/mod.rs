mod expiry;
mod followed;
mod held_answer;
mod held_answers;
mod moved_page;
mod onward;
mod page_answers;

pub(crate) use followed::Followed;
pub(crate) use held_answers::HeldAnswers;
pub(crate) use moved_page::{left_page, moved_page};
pub(crate) use onward::Onward;
pub use page_answers::PageAnswers;

use crate::message::ArrowRequest;

pub(crate) const MOST_REDIRECTS: usize = 10;
const KEEPS_THE_REQUEST: [u16; 2] = [307, 308];
const ABOUT_THE_BODY: [&str; 2] = ["content-type", "content-length"];
const NAVIGATION: &str = "navigate";
const MARKS_A_PAGE_LOAD: (&str, &str) = ("upgrade-insecure-requests", "1");

pub(crate) fn loads_page(request: &ArrowRequest) -> bool {
    if let Some(mode) = request.headers.get("sec-fetch-mode") {
        return mode.eq_ignore_ascii_case(NAVIGATION);
    }
    let (name, value) = MARKS_A_PAGE_LOAD;
    request.headers.get(name) == Some(value)
}

pub(crate) fn is_same_page(
    one: &str,
    other: &str,
) -> bool {
    without_fragment(one) == without_fragment(other)
}

pub(crate) fn place_to_load<'a>(
    asked: &str,
    address: &'a str,
) -> &'a str {
    if is_same_page(asked, address) {
        return without_fragment(address);
    }
    address
}

pub(crate) fn redirected(
    request: ArrowRequest,
    status: u16,
    address: String,
) -> ArrowRequest {
    let keeps = KEEPS_THE_REQUEST.contains(&status) || request.method == "HEAD";
    if keeps {
        return ArrowRequest {
            uri: address,
            ..request
        };
    }
    let mut headers = request.headers;
    for name in ABOUT_THE_BODY {
        headers.remove(name);
    }
    ArrowRequest {
        headers,
        ..ArrowRequest::get(address)
    }
}

fn without_fragment(address: &str) -> &str {
    address.split('#').next().unwrap_or(address)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Headers;

    fn asking(headers: &[(&str, &str)]) -> ArrowRequest {
        ArrowRequest {
            headers: headers.iter().copied().collect(),
            ..ArrowRequest::get("arrow-app://a/")
        }
    }

    #[test]
    fn a_page_load_is_told_from_what_a_page_loads() {
        for (headers, wanted) in [
            (
                vec![("Sec-Fetch-Mode", "navigate"), ("Accept", "*/*")],
                true,
            ),
            (vec![("Sec-Fetch-Mode", "cors"), MARKS_A_PAGE_LOAD], false),
            (vec![MARKS_A_PAGE_LOAD], true),
            (vec![("Accept", "text/html")], false),
            (vec![("Accept", "*/*")], false),
            (vec![], false),
        ] {
            assert_eq!(loads_page(&asking(&headers)), wanted, "{headers:?}");
        }
    }

    #[test]
    fn a_form_is_sent_again_only_when_the_answer_asks_for_it() {
        let form = ArrowRequest {
            method: "POST".into(),
            uri: "arrow-app://a/login".into(),
            headers: [("content-type", "text/plain"), ("x-kept", "1")]
                .into_iter()
                .collect(),
            body: b"name".to_vec(),
        };
        let next = || "arrow-app://a/home".to_owned();
        let read = ArrowRequest {
            headers: [("x-kept", "1")].into_iter().collect::<Headers>(),
            ..ArrowRequest::get(next())
        };
        for status in [301, 302, 303] {
            assert_eq!(redirected(form.clone(), status, next()), read, "{status}");
        }
        for status in KEEPS_THE_REQUEST {
            let wanted = ArrowRequest {
                uri: next(),
                ..form.clone()
            };
            assert_eq!(redirected(form.clone(), status, next()), wanted, "{status}");
        }
    }

    #[test]
    fn a_fragment_makes_no_other_page() {
        assert!(is_same_page("arrow-app://a/x#top", "arrow-app://a/x"));
        assert!(!is_same_page("arrow-app://a/x?y", "arrow-app://a/x"));
    }

    #[test]
    fn a_page_sent_to_itself_loads_again_instead_of_only_scrolling() {
        for (address, wanted) in [
            ("arrow-app://a/x#top", "arrow-app://a/x"),
            ("arrow-app://a/y#top", "arrow-app://a/y#top"),
        ] {
            assert_eq!(place_to_load("arrow-app://a/x", address), wanted);
        }
    }
}
