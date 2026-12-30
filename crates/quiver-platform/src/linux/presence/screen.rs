use std::os::fd::{AsRawFd as _, RawFd};

use x11rb::connection::Connection as _;
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, Window,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use super::atoms::Atoms;
use crate::presence::one_is_in_sight;

const ANY_LENGTH: u32 = u32::MAX;

pub(super) struct Screen {
    connection: RustConnection,
    root: Window,
    atoms: Atoms,
}

impl Screen {
    pub fn connect() -> Option<Self> {
        let (connection, number) = RustConnection::connect(None).ok()?;
        let root = connection.setup().roots.get(number)?.root;
        let atoms = Atoms::new(&connection).ok()?.reply().ok()?;
        let screen = Self {
            connection,
            root,
            atoms,
        };
        screen.follow(root).ok()?;
        Some(screen)
    }

    pub fn descriptor(&self) -> RawFd {
        self.connection.stream().as_raw_fd()
    }

    pub fn has_news(&self) -> Result<bool, ConnectionError> {
        let mut has_news = false;
        while let Some(event) = self.connection.poll_for_event()? {
            has_news |= is_news(&event, self.root, &self.atoms);
        }
        Ok(has_news)
    }

    pub fn shows_quiver(&self) -> Result<bool, ReplyError> {
        loop {
            let is_shown = self.ask()?.unwrap_or(true);
            if !self.has_news()? {
                return Ok(is_shown);
            }
        }
    }

    fn ask(&self) -> Result<Option<bool>, ReplyError> {
        let listed = self.read(self.root, self.atoms._NET_CLIENT_LIST, AtomEnum::WINDOW)?;
        let mut hidden = Vec::new();
        for window in listed.into_iter().filter(|window| self.is_ours(*window)) {
            self.follow(window)?;
            hidden.push(self.is_hidden(window));
        }
        Ok(one_is_in_sight(hidden))
    }

    fn follow(
        &self,
        window: Window,
    ) -> Result<(), ConnectionError> {
        let events = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        self.connection
            .change_window_attributes(window, &events)?
            .ignore_error();
        self.connection.flush()
    }

    fn read(
        &self,
        window: Window,
        property: Atom,
        kind: AtomEnum,
    ) -> Result<Vec<u32>, ReplyError> {
        let reply = self
            .connection
            .get_property(false, window, property, kind, 0, ANY_LENGTH)?
            .reply()?;
        Ok(reply.value32().into_iter().flatten().collect())
    }

    fn is_ours(
        &self,
        window: Window,
    ) -> bool {
        self.read(window, self.atoms._NET_WM_PID, AtomEnum::CARDINAL)
            .is_ok_and(|owner| owner == [std::process::id()])
    }

    fn is_hidden(
        &self,
        window: Window,
    ) -> bool {
        self.read(window, self.atoms._NET_WM_STATE, AtomEnum::ATOM)
            .is_ok_and(|states| states.contains(&self.atoms._NET_WM_STATE_HIDDEN))
    }
}

fn is_news(
    event: &Event,
    root: Window,
    atoms: &Atoms,
) -> bool {
    let Event::PropertyNotify(change) = event else {
        return false;
    };
    let wanted = match change.window == root {
        true => atoms._NET_CLIENT_LIST,
        false => atoms._NET_WM_STATE,
    };
    change.atom == wanted
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::{Property, PropertyNotifyEvent};

    use super::*;

    #[test]
    fn a_new_window_and_a_window_in_another_state_are_news() {
        let atoms = Atoms {
            _NET_CLIENT_LIST: 1,
            _NET_WM_PID: 2,
            _NET_WM_STATE: 3,
            _NET_WM_STATE_HIDDEN: 4,
        };
        let (root, ours) = (10, 11);
        for (window, atom, wanted) in [
            (root, atoms._NET_CLIENT_LIST, true),
            (root, atoms._NET_WM_STATE, false),
            (ours, atoms._NET_WM_STATE, true),
            (ours, atoms._NET_WM_PID, false),
        ] {
            let change = Event::PropertyNotify(PropertyNotifyEvent {
                response_type: 28,
                sequence: 0,
                window,
                atom,
                time: 0,
                state: Property::NEW_VALUE,
            });
            assert_eq!(is_news(&change, root, &atoms), wanted, "{window} {atom}");
        }
        assert!(!is_news(&Event::Unknown(Vec::new()), root, &atoms));
    }
}
