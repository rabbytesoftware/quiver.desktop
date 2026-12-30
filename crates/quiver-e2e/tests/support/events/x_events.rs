use std::collections::HashSet;

use tokio::io::unix::AsyncFd;
use x11rb::connection::Connection as _;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt as _, EventMask};
use x11rb::protocol::ErrorKind;

use super::x_server::XServer;

pub struct XEvents {
    server: AsyncFd<XServer>,
    watched: HashSet<u32>,
}

impl XEvents {
    pub fn of_the_screen() -> Self {
        let server = XServer::connect();
        let root = server.root();
        let mut events = Self {
            server: unsafe { AsyncFd::register(server) }.expect("wait on the X server"),
            watched: HashSet::new(),
        };
        events.watch(root);
        events
    }

    pub fn watch(
        &mut self,
        window: u32,
    ) -> bool {
        if !self.watched.insert(window) {
            return false;
        }
        let kinds = EventMask::SUBSTRUCTURE_NOTIFY
            | EventMask::STRUCTURE_NOTIFY
            | EventMask::PROPERTY_CHANGE;
        let wanted = ChangeWindowAttributesAux::new().event_mask(kinds);
        let server = self.server.get_ref().connection();
        let answer = server
            .change_window_attributes(window, &wanted)
            .expect("ask for a window's events")
            .check();
        match answer {
            Ok(()) => true,
            Err(ReplyError::X11Error(refusal)) if refusal.error_kind == ErrorKind::Window => true,
            Err(error) => panic!("the events of window {window:#x}: {error}"),
        }
    }

    pub async fn next(&self) {
        while !self.any_came() {
            let mut ready = self.server.readable().await.expect("the X server");
            ready.clear_ready();
        }
    }

    fn any_came(&self) -> bool {
        let server = self.server.get_ref().connection();
        let mut any = false;
        while let Some(_event) = server.poll_for_event().expect("the X server's events") {
            any = true;
        }
        any
    }
}
