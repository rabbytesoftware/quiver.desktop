use x11rb::cookie::VoidCookie;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

use super::x_error::x_error;
use crate::Result;

pub fn hide_window(window: u32) -> Result<()> {
    let (connection, _) = RustConnection::connect(None).map_err(x_error)?;
    connection
        .unmap_window(window)
        .map_err(ReplyError::from)
        .and_then(VoidCookie::check)
        .map_err(x_error)
}

#[cfg(test)]
mod tests {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::MapState;

    use super::*;
    use crate::linux::testing::open_window;

    #[test]
    fn a_window_is_hidden_and_one_that_went_is_an_error() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let window = open_window(&connection, connection.setup().roots[screen].root);
        connection.map_window(window).unwrap().check().unwrap();
        let is_shown = || {
            let asked = connection.get_window_attributes(window).unwrap();
            asked.reply().unwrap().map_state != MapState::UNMAPPED
        };
        assert!(is_shown());
        hide_window(window).unwrap();
        assert!(!is_shown());
        let destroyed = connection.destroy_window(window).unwrap();
        destroyed.check().unwrap();
        assert!(hide_window(window).is_err());
    }
}
