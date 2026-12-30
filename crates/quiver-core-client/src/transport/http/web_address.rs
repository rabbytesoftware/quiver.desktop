use url::Url;

const PLAIN: &str = "http";
const SECURE: &str = "https";

pub(crate) fn web_address(address: &str) -> String {
    let address = address.trim_end_matches('/');
    let Some((scheme, place)) = address.split_once("://") else {
        return address.to_owned();
    };
    let scheme = match scheme.to_ascii_lowercase() {
        scheme if scheme == "tcp" => "http".to_owned(),
        scheme => scheme,
    };
    format!("{scheme}://{place}")
}

pub(crate) fn over_https(place: &Url) -> Option<Url> {
    if place.scheme() != PLAIN {
        return None;
    }
    let mut secure = place.clone();
    secure.set_scheme(SECURE).ok()?;
    Some(secure)
}

pub(crate) fn is_https(address: &str) -> bool {
    Url::parse(address).is_ok_and(|address| address.scheme() == SECURE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_written_the_way_the_web_does_it() {
        for (address, wanted, secure) in [
            ("tcp://h:1", "http://h:1", false),
            ("TCP://h:1/", "http://h:1", false),
            ("HTTP://h/home/", "http://h/home", false),
            ("HTTPS://h", "https://h", true),
            ("https://h/tcp://x", "https://h/tcp://x", true),
            ("https.h", "https.h", false),
        ] {
            assert_eq!(web_address(address), wanted);
            assert_eq!(is_https(address), secure, "{address}");
        }
    }

    #[test]
    fn only_a_place_over_http_has_one_over_https() {
        for (place, wanted) in [
            ("http://h/a?b", Some("https://h/a?b")),
            ("http://h:80/", Some("https://h/")),
            ("http://h:8080/", Some("https://h:8080/")),
            ("https://h/", None),
            ("ws://h/", None),
        ] {
            let secure = over_https(&Url::parse(place).unwrap());
            assert_eq!(secure.as_ref().map(Url::as_str), wanted);
        }
    }
}
