use std::fs::remove_file;
use std::io::{self, ErrorKind};
use std::path::Path;

use tokio::net::{UnixListener, UnixStream};

#[derive(Debug)]
pub(in crate::instance) struct Doorbell(UnixListener);

impl Doorbell {
    pub fn hang(address: &Path) -> io::Result<Self> {
        remove_file(address).or_else(|error| match error.kind() {
            ErrorKind::NotFound => Ok(()),
            _ => Err(error),
        })?;
        UnixListener::bind(address).map(Self)
    }

    pub async fn next_visitor(&mut self) -> io::Result<UnixStream> {
        self.0.accept().await.map(|(visitor, _)| visitor)
    }
}

pub(in crate::instance) async fn reach(address: &Path) -> io::Result<UnixStream> {
    UnixStream::connect(address).await
}
