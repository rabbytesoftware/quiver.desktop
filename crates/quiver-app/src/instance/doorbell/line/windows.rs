use std::io::{self, ErrorKind};
use std::os::windows::io::{AsRawHandle as _, BorrowedHandle};
use std::path::{Path, PathBuf};

use quiver_platform::windows::{with_rights_for_this_user, PipeServer};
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
        Ok(Self {
            address: address.to_path_buf(),
            waiting: made_with(ServerOptions::new().first_pipe_instance(true), address)?,
        })
    }

    pub async fn next_visitor(&mut self) -> io::Result<NamedPipeServer> {
        let arrived = self.waiting.connect().await;
        let next = made_with(&ServerOptions::new(), &self.address)?;
        let visitor = std::mem::replace(&mut self.waiting, next);
        arrived.map(|()| visitor)
    }
}

fn made_with(
    options: &ServerOptions,
    address: &Path,
) -> io::Result<NamedPipeServer> {
    with_rights_for_this_user(|rights| unsafe {
        options.create_with_security_attributes_raw(address, rights)
    })?
}

pub(in crate::instance) async fn reach(address: &Path) -> io::Result<NamedPipeClient> {
    let line = ClientOptions::new().open(address)?;
    let server = PipeServer::of(unsafe { BorrowedHandle::borrow_raw(line.as_raw_handle()) })?;
    if !server.is_run_by_this_user()? {
        return Err(ErrorKind::PermissionDenied.into());
    }
    if let Err(error) = server.let_come_forward() {
        log::warn!("the window may stay behind others: {error}");
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_name_somebody_else_took_first_is_not_shared_with_them() {
        let address = PathBuf::from(format!(r"\\.\pipe\quiver-test-{}", std::process::id()));
        let _first = Doorbell::hang(&address).unwrap();
        assert!(Doorbell::hang(&address).is_err());
    }
}
