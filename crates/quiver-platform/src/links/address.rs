use url::Url;

const PAGE_SCHEME: &str = "arrow-app";
const WINDOWS_PAGE_SCHEME: &str = "http";
const WINDOWS_HOST_PREFIX: &str = "arrow-app.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Address {
    scheme: String,
    host: Option<String>,
    port: Option<u16>,
}

impl Address {
    pub fn of(url: &Url) -> Self {
        Self {
            scheme: url.scheme().to_owned(),
            host: url.host_str().map(str::to_ascii_lowercase),
            port: url.port_or_known_default(),
        }
    }

    pub fn on_windows(&self) -> Option<Self> {
        if self.scheme != PAGE_SCHEME {
            return None;
        }
        let host = self.host.as_deref()?;
        Url::parse(&format!(
            "{WINDOWS_PAGE_SCHEME}://{WINDOWS_HOST_PREFIX}{host}/"
        ))
        .ok()
        .map(|url| Self::of(&url))
    }
}
