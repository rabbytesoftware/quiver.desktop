#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReleaseResolveErrorKind {
    Offline,
    RateLimited,
    NoRelease,
    Http,
    Malformed,
    NoAsset,
    UnsupportedPlatform,
    Unverifiable,
    NothingAhead,
}

impl ReleaseResolveErrorKind {
    pub fn wire(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::RateLimited => "rate_limited",
            Self::NoRelease => "no_release",
            Self::Http => "http",
            Self::Malformed => "malformed",
            Self::NoAsset => "no_asset",
            Self::UnsupportedPlatform => "unsupported_platform",
            Self::Unverifiable => "unverifiable",
            Self::NothingAhead => "nothing_ahead",
        }
    }

    pub fn parse(kind: &str) -> Option<Self> {
        Some(match kind {
            "offline" => Self::Offline,
            "rate_limited" => Self::RateLimited,
            "no_release" => Self::NoRelease,
            "http" => Self::Http,
            "malformed" => Self::Malformed,
            "no_asset" => Self::NoAsset,
            "unsupported_platform" => Self::UnsupportedPlatform,
            "unverifiable" => Self::Unverifiable,
            "nothing_ahead" => Self::NothingAhead,
            _ => return None,
        })
    }
}
