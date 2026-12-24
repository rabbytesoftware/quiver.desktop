use std::io;
use std::os::windows::io::{AsRawHandle as _, BorrowedHandle};
use std::path::{Path, PathBuf};

use quiver_platform::windows::let_come_forward;
use tokio::net::windows::named_pipe::{
    ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
};

#[derive(Debug)]
pub(in crate::instance) struct Doorbell {
    address: PathBuf,
    waiting: NamedPipeServer,
}

impl Doorbell {
    pub fn hang(address: &Path) -> io::Result<Self> {
        let waiting = ServerOptions::new()
            .first_pipe_instance(true)
            .create(address)?;
        Ok(Self {
            address: address.to_path_buf(),
            waiting,
        })
    }

    pub async fn next_visitor(&mut self) -> io::Result<NamedPipeServer> {
        let arrived = self.waiting.connect().await;
        let next = ServerOptions::new().create(&self.address)?;
        let visitor = std::mem::replace(&mut self.waiting, next);
        arrived.map(|()| visitor)
    }
}

pub(in crate::instance) async fn reach(address: &Path) -> io::Result<NamedPipeClient> {
    let line = ClientOptions::new().open(address)?;
    let pipe = unsafe { BorrowedHandle::borrow_raw(line.as_raw_handle()) };
    if let Err(error) = let_come_forward(pipe) {
        log::warn!("the window may stay behind others: {error}");
    }
    Ok(line)
}
