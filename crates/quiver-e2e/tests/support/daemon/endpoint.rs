use std::path::PathBuf;

use tokio::net::{TcpStream, UnixStream};

use super::wire::Wire;

#[derive(Clone)]
pub enum Endpoint {
    Unix(PathBuf),
    Tcp(u16),
}

impl Endpoint {
    pub async fn connect(&self) -> std::io::Result<Box<dyn Wire>> {
        Ok(match self {
            Self::Unix(socket) => Box::new(UnixStream::connect(socket).await?),
            Self::Tcp(port) => Box::new(TcpStream::connect(("127.0.0.1", *port)).await?),
        })
    }
}
