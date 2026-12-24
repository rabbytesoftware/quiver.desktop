use std::os::fd::{AsRawFd, RawFd};

use x11rb::connection::Connection as _;
use x11rb::cookie::VoidCookie;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt as _, EventMask, InputFocus as RevertTo,
};
use x11rb::rust_connection::RustConnection;
use x11rb::CURRENT_TIME;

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
