use std::os::fd::{AsRawFd, RawFd};

use x11rb::connection::Connection as _;
use x11rb::cookie::{Cookie, VoidCookie};
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt as _, EventMask, InputFocus as RevertTo,
};
use x11rb::rust_connection::RustConnection;
use x11rb::{CURRENT_TIME, NONE};

use super::FocusChange;
use crate::{Error, Result};

const POINTER_ROOT: u32 = 1;
const NO_WINDOW: [u32; 2] = [NONE, POINTER_ROOT];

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
            if NO_WINDOW.contains(&around) {
                return Ok(false);
            }
            around = self.parent_of(around)?;
        }
        Ok(true)
    }

    fn parent_of(
        &self,
        window: u32,
    ) -> Result<u32> {
        self.connection
            .query_tree(window)
            .map_err(ReplyError::from)
            .and_then(Cookie::reply)
            .map(|tree| tree.parent)
            .map_err(failed)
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
}
