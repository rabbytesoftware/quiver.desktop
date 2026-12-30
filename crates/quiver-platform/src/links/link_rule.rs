use url::Url;

use super::address::Address;
use super::LinkTarget;

const FILE_OF_A_PAGE: &str = "blob:";
const FRAME_SCHEME: &str = "about";
const EXTERNAL_SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRule {
    own: Vec<Address>,
}

impl LinkRule {
    pub fn of_page(page: &str) -> Self {
        let Ok(url) = Url::parse(page) else {
            return Self { own: Vec::new() };
        };
        let address = Address::of(&url);
        let own = [address.on_windows(), Some(address)]
            .into_iter()
            .flatten()
            .collect();
        Self { own }
    }

    pub fn may_save(
        &self,
        link: &str,
    ) -> bool {
        self.is_own_file(link) || self.decide(link) == LinkTarget::Page
    }

    pub fn is_own_file(
        &self,
        link: &str,
    ) -> bool {
        link.strip_prefix(FILE_OF_A_PAGE)
            .is_some_and(|maker| self.decide(maker) == LinkTarget::Page)
    }

    pub fn decide(
        &self,
        link: &str,
    ) -> LinkTarget {
        let Ok(url) = Url::parse(link) else {
            return LinkTarget::Refuse;
        };
        if self.own.contains(&Address::of(&url)) {
            return LinkTarget::Page;
        }
        if url.scheme() == FRAME_SCHEME {
            return LinkTarget::Frame;
        }
        if EXTERNAL_SCHEMES.contains(&url.scheme()) {
            return LinkTarget::SystemBrowser;
        }
        LinkTarget::Refuse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "arrow-app://0123abcd.localhost/";

    #[test]
    fn a_page_keeps_its_own_addresses_and_hands_the_web_to_the_browser() {
        const CASES: [(&str, LinkTarget); 19] = [
            (
                "arrow-app://0123abcd.localhost/login?next=%2F",
                LinkTarget::Page,
            ),
            ("arrow-app://0123ABCD.localhost/a#b", LinkTarget::Page),
            (
                "http://arrow-app.0123abcd.localhost/login",
                LinkTarget::Page,
            ),
            ("about:blank", LinkTarget::Frame),
            ("about:srcdoc", LinkTarget::Frame),
            ("blob:arrow-app://0123abcd.localhost/7f", LinkTarget::Refuse),
            ("data:text/html,hello", LinkTarget::Refuse),
            ("https://example.com/", LinkTarget::SystemBrowser),
            ("http://127.0.0.1:7860/", LinkTarget::SystemBrowser),
            ("HTTPS://EXAMPLE.COM", LinkTarget::SystemBrowser),
            ("mailto:someone@example.com", LinkTarget::SystemBrowser),
            ("tel:+541112345678", LinkTarget::SystemBrowser),
            ("arrow-app://ffff.localhost/", LinkTarget::Refuse),
            ("quiver://localhost/v0/arrows", LinkTarget::Refuse),
            ("file:///etc/passwd", LinkTarget::Refuse),
            ("javascript:alert(1)", LinkTarget::Refuse),
            ("ms-settings:privacy", LinkTarget::Refuse),
            ("/relative", LinkTarget::Refuse),
            ("", LinkTarget::Refuse),
        ];
        let rule = LinkRule::of_page(PAGE);
        for (link, wanted) in CASES {
            assert_eq!(rule.decide(link), wanted, "{link}");
        }
    }

    #[test]
    fn a_page_saves_only_what_is_its_own() {
        const CASES: [(&str, bool, bool); 8] = [
            ("arrow-app://0123abcd.localhost/a.zip", true, false),
            ("http://arrow-app.0123abcd.localhost/a.zip", true, false),
            ("blob:arrow-app://0123abcd.localhost/7f", true, true),
            ("blob:http://arrow-app.0123abcd.localhost/7f", true, true),
            ("blob:arrow-app://ffff.localhost/7f", false, false),
            ("blob:null/7f", false, false),
            ("data:text/plain,a", false, false),
            ("https://example.com/a.zip", false, false),
        ];
        let rule = LinkRule::of_page(PAGE);
        for (link, may_save, is_own_file) in CASES {
            assert_eq!(rule.may_save(link), may_save, "{link}");
            assert_eq!(rule.is_own_file(link), is_own_file, "{link}");
        }
    }

    #[test]
    fn a_page_on_a_local_address_keeps_that_address_and_port_only() {
        const CASES: [(&str, LinkTarget); 5] = [
            ("http://127.0.0.1:7860/login", LinkTarget::Page),
            ("http://127.0.0.1:7861/", LinkTarget::SystemBrowser),
            ("http://localhost:7860/", LinkTarget::SystemBrowser),
            ("https://127.0.0.1:7860/", LinkTarget::SystemBrowser),
            ("arrow-app://0123abcd.localhost/", LinkTarget::Refuse),
        ];
        let rule = LinkRule::of_page("http://127.0.0.1:7860/");
        for (link, wanted) in CASES {
            assert_eq!(rule.decide(link), wanted, "{link}");
        }
    }

    #[test]
    fn a_page_without_an_address_keeps_nothing_of_its_own() {
        let rule = LinkRule::of_page("not an address");
        assert_eq!(rule.decide("not an address"), LinkTarget::Refuse);
        assert_eq!(
            rule.decide("https://example.com"),
            LinkTarget::SystemBrowser
        );
    }
}
