#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLink {
    pub label: String,
    pub url: String,
}

const SECURE: &str = "https://";
const PLAIN: &str = "http://";

impl PageLink {
    pub fn to(address: &str) -> Option<Self> {
        let bare = address
            .strip_prefix(SECURE)
            .or_else(|| address.strip_prefix(PLAIN))
            .unwrap_or(address);
        let label = bare.trim_end_matches('/');
        let has_other_scheme = label.contains("://") || label.starts_with("javascript:");
        if label.is_empty() || has_other_scheme {
            return None;
        }
        let scheme = match address.starts_with(PLAIN) {
            true => PLAIN,
            false => SECURE,
        };
        Some(Self {
            label: label.into(),
            url: format!("{scheme}{bare}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_only_ever_leads_to_a_web_page() {
        for (address, expected) in [
            (
                "github.com/a/b",
                Some(("github.com/a/b", "https://github.com/a/b")),
            ),
            ("https://a.com/", Some(("a.com", "https://a.com/"))),
            ("http://a.com", Some(("a.com", "http://a.com"))),
            ("", None),
            ("https://", None),
            ("file:///etc/passwd", None),
            ("javascript:alert(1)", None),
        ] {
            let link = PageLink::to(address);
            let read = link.as_ref().map(|l| (l.label.as_str(), l.url.as_str()));
            assert_eq!(read, expected, "{address}");
        }
    }
}
