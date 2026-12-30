use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Offline(String),
    #[error("{0}")]
    RateLimited(String),
    #[error("{0}")]
    NoRelease(String),
    #[error("{0}")]
    Http(String),
    #[error("{0}")]
    Malformed(String),
    #[error("{0}")]
    NoAsset(String),
    #[error("{0}")]
    UnsupportedPlatform(String),
}

pub mod kind {
    pub const OFFLINE: &str = "offline";
    pub const RATE_LIMITED: &str = "rate_limited";
    pub const NO_RELEASE: &str = "no_release";
    pub const HTTP: &str = "http";
    pub const MALFORMED: &str = "malformed";
    pub const NO_ASSET: &str = "no_asset";
    pub const UNSUPPORTED_PLATFORM: &str = "unsupported_platform";
}

impl Error {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Offline(_) => kind::OFFLINE,
            Self::RateLimited(_) => kind::RATE_LIMITED,
            Self::NoRelease(_) => kind::NO_RELEASE,
            Self::Http(_) => kind::HTTP,
            Self::Malformed(_) => kind::MALFORMED,
            Self::NoAsset(_) => kind::NO_ASSET,
            Self::UnsupportedPlatform(_) => kind::UNSUPPORTED_PLATFORM,
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::Offline(d)
            | Self::RateLimited(d)
            | Self::NoRelease(d)
            | Self::Http(d)
            | Self::Malformed(d)
            | Self::NoAsset(d)
            | Self::UnsupportedPlatform(d) => d,
        }
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("Error", 2)?;
        out.serialize_field("kind", self.kind())?;
        out.serialize_field("detail", self.detail())?;
        out.end()
    }
}
