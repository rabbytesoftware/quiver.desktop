use std::os::fd::{AsRawFd, RawFd};

use x11rb::connection::Connection as _;
use x11rb::cookie::{Cookie, VoidCookie};
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt as _, EventMask, InputFocus as RevertTo,
};
use x11rb::protocol::ErrorKind;
use x11rb::rust_connection::RustConnection;
use x11rb::{CURRENT_TIME, NONE};

use super::FocusChange;
use crate::{Error, Result};

#[derive(Debug)]
pub struct InputFocus {
    connection: RustConnection,
}

impl InputFocus {
    pub fn connect() -> Result<Self> {
        let (connection, _) = RustConnection::connect(None).map_err(failed)?;
        Ok(Self { connection })
    }

    pub fn give_to(
        &self,
        window: u32,
    ) -> Result<()> {
        self.connection
            .set_input_focus(RevertTo::PARENT, window, CURRENT_TIME)
            .map_err(ReplyError::from)
            .and_then(VoidCookie::check)
            .map_err(failed)
    }

    pub fn is_inside(
        &self,
        window: u32,
    ) -> Result<bool> {
        let held = self
            .connection
            .get_input_focus()
            .map_err(ReplyError::from)
            .and_then(Cookie::reply)
            .map_err(failed)?;
        let mut around = held.focus;
        while around != window {
            match self.parent_of(around)? {
                Some(parent) => around = parent,
                None => return Ok(false),
            }
        }
        Ok(true)
    }

    fn parent_of(
        &self,
        window: u32,
    ) -> Result<Option<u32>> {
        let asked = self.connection.query_tree(window);
        match asked.map_err(ReplyError::from).and_then(Cookie::reply) {
            Ok(tree) => Ok(Some(tree.parent).filter(|parent| *parent != NONE)),
            Err(ReplyError::X11Error(error)) if error.error_kind == ErrorKind::Window => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    pub fn follow(
        &self,
        window: u32,
    ) -> Result<()> {
        let events = ChangeWindowAttributesAux::new().event_mask(EventMask::FOCUS_CHANGE);
        self.connection
            .change_window_attributes(window, &events)
            .map_err(ReplyError::from)
            .and_then(VoidCookie::check)
            .map_err(failed)
    }

    pub fn changes(&self) -> Vec<FocusChange> {
        std::iter::from_fn(|| self.connection.poll_for_event().ok().flatten())
            .filter_map(|event| FocusChange::of(&event))
            .collect()
    }
}

impl AsRawFd for InputFocus {
    fn as_raw_fd(&self) -> RawFd {
        self.connection.stream().as_raw_fd()
    }
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::KeyboardFocus(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::testing::open_window;

    #[test]
    fn a_window_has_the_focus_when_a_window_inside_it_holds_it() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let [window, other] = [(); 2].map(|()| open_window(&connection, root));
        let page = open_window(&connection, window);
        for shown in [window, other, page] {
            connection.map_window(shown).unwrap().check().unwrap();
        }
        let focus = InputFocus::connect().unwrap();
        for (holds, expected) in [(page, [true, false]), (other, [false, true])] {
            focus.give_to(holds).unwrap();
            let inside = [window, other].map(|window| focus.is_inside(window).unwrap());
            assert_eq!(inside, expected);
        }
        focus.give_to(NONE).unwrap();
        assert!(!focus.is_inside(window).unwrap());
    }

    #[test]
    fn a_window_that_went_while_its_parents_were_asked_for_is_inside_nothing() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let gone = open_window(&connection, root);
        let focus = InputFocus::connect().unwrap();
        assert_eq!(focus.parent_of(gone).unwrap(), Some(root));
        assert_eq!(focus.parent_of(root).unwrap(), None);
        connection.destroy_window(gone).unwrap().check().unwrap();
        assert_eq!(focus.parent_of(gone).unwrap(), None);
    }
}
