use x11rb::connection::Connection as _;
use x11rb::cookie::Cookie;
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as _, GetPropertyReply, Window};
use x11rb::protocol::ErrorKind;
use x11rb::rust_connection::RustConnection;
use x11rb::x11_utils::TryParse;

use super::x_error::x_error;
use crate::{Result, APP_IDENTIFIER};

const MAX_DEPTH: u8 = 4;
const END_OF_A_NAME: u8 = 0;
const ONE_NUMBER: u32 = 1;
const LONGEST_CLASS: u32 = 64;

pub(super) struct XServer {
    connection: RustConnection,
    root: Window,
    pid_atom: Atom,
    pid: u32,
}

impl XServer {
    pub fn connect(pid: u32) -> Result<Self> {
        let (connection, screen) = RustConnection::connect(None).map_err(x_error)?;
        let root = connection.setup().roots[screen].root;
        let named = connection
            .intern_atom(false, b"_NET_WM_PID")
            .map_err(ReplyError::from)
            .and_then(Cookie::reply)
            .map_err(x_error)?;
        Ok(Self {
            connection,
            root,
            pid_atom: named.atom,
            pid,
        })
    }

    pub fn newest_except(
        &self,
        known: &[Window],
    ) -> Option<Window> {
        let mut level = vec![self.root];
        let mut found = Vec::new();
        for _ in 0..MAX_DEPTH {
            level = level
                .iter()
                .flat_map(|window| self.children(*window))
                .collect();
            found.extend(&level);
        }
        found
            .into_iter()
            .filter(|window| !known.contains(window) && self.is_quivers(*window))
            .max()
    }

    fn children(
        &self,
        window: Window,
    ) -> Vec<Window> {
        let tree = answer_of(self.connection.query_tree(window));
        tree.map(|tree| tree.children).unwrap_or_default()
    }

    fn is_quivers(
        &self,
        window: Window,
    ) -> bool {
        let owner = self.read(window, self.pid_atom, AtomEnum::CARDINAL, ONE_NUMBER);
        let is_ours = owner.and_then(|owner| owner.value32()?.next()) == Some(self.pid);
        is_ours && self.has_the_class_of_quiver(window)
    }

    fn has_the_class_of_quiver(
        &self,
        window: Window,
    ) -> bool {
        self.read(
            window,
            AtomEnum::WM_CLASS.into(),
            AtomEnum::STRING,
            LONGEST_CLASS,
        )
        .is_some_and(|class| {
            let mut names = class.value.split(|byte| *byte == END_OF_A_NAME);
            names.any(|name| name == APP_IDENTIFIER.as_bytes())
        })
    }

    fn read(
        &self,
        window: Window,
        property: Atom,
        kind: AtomEnum,
        length: u32,
    ) -> Option<GetPropertyReply> {
        answer_of(
            self.connection
                .get_property(false, window, property, kind, 0, length),
        )
    }
}

fn answer_of<Answer: TryParse>(
    asked: std::result::Result<Cookie<'_, RustConnection, Answer>, ConnectionError>
) -> Option<Answer> {
    match asked.map_err(ReplyError::from).and_then(Cookie::reply) {
        Ok(answer) => Some(answer),
        Err(ReplyError::X11Error(error)) if error.error_kind == ErrorKind::Window => None,
        Err(error) => {
            log::warn!("the X server doesn't answer: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::PropMode;
    use x11rb::wrapper::ConnectionExt as _;

    use super::*;
    use crate::linux::testing::open_window;

    const NOBODY: u32 = u32::MAX;

    fn open(
        server: &XServer,
        parent: Window,
        class: &str,
    ) -> Window {
        let window = open_window(&server.connection, parent);
        let connection = &server.connection;
        let (replace, class) = (PropMode::REPLACE, format!("{class}\0{class}\0"));
        for set in [
            connection.change_property32(
                replace,
                window,
                server.pid_atom,
                AtomEnum::CARDINAL,
                &[server.pid],
            ),
            connection.change_property8(
                replace,
                window,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                class.as_bytes(),
            ),
        ] {
            set.unwrap().check().unwrap();
        }
        window
    }

    #[test]
    fn the_window_that_opened_is_found_among_those_that_are_known_or_not_of_quiver() {
        let server = XServer::connect(NOBODY).unwrap();
        open(&server, server.root, "quiver");
        assert_eq!(server.newest_except(&[]), None);
        let first = open(&server, server.root, APP_IDENTIFIER);
        assert_eq!(server.newest_except(&[]), Some(first));
        assert_eq!(server.newest_except(&[first]), None);
        let inside = open(&server, first, APP_IDENTIFIER);
        assert_eq!(server.newest_except(&[first]), Some(inside));
        assert_eq!(server.newest_except(&[]), Some(inside));
    }

    #[test]
    fn a_window_that_went_meanwhile_stops_nothing() {
        let server = XServer::connect(NOBODY - 1).unwrap();
        let gone = open(&server, server.root, APP_IDENTIFIER);
        let destroyed = server.connection.destroy_window(gone).unwrap();
        destroyed.check().unwrap();
        assert!(!server.is_quivers(gone));
        assert!(server.children(gone).is_empty());
        assert_eq!(server.newest_except(&[]), None);
    }
}
