use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Upstream(String),
    #[error("unknown arrow host {0}")]
    UnknownHost(String),
    #[error("unsafe websocket path")]
    UnsafeWsPath,
}
