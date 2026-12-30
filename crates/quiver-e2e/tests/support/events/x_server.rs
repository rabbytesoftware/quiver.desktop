use std::os::fd::{AsRawFd, RawFd};

use x11rb::connection::Connection as _;
use x11rb::rust_connection::RustConnection;

pub struct XServer {
    connection: RustConnection,
    screen: usize,
}

impl XServer {
    pub fn connect() -> Self {
        let (connection, screen) = x11rb::connect(None).expect("the X server");
        Self { connection, screen }
    }

    pub fn connection(&self) -> &RustConnection {
        &self.connection
    }

    pub fn root(&self) -> u32 {
        self.connection.setup().roots[self.screen].root
    }
}

impl AsRawFd for XServer {
    fn as_raw_fd(&self) -> RawFd {
        self.connection.stream().as_raw_fd()
    }
}
