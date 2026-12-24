use x11rb::cookie::{Cookie, VoidCookie};
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, PropMode};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::x_error::x_error;
use crate::Result;

pub fn keep_over(
    window: u32,
    parent: u32,
) -> Result<()> {
    let (connection, _) = RustConnection::connect(None).map_err(x_error)?;
    connection
        .get_window_attributes(parent)
        .map_err(ReplyError::from)
        .and_then(Cookie::reply)
        .map_err(x_error)?;
    let property = AtomEnum::WM_TRANSIENT_FOR;
    connection
        .change_property32(
            PropMode::REPLACE,
            window,
            property,
            AtomEnum::WINDOW,
            &[parent],
        )
        .map_err(ReplyError::from)
        .and_then(VoidCookie::check)
        .map_err(x_error)
}

#[cfg(test)]
mod tests {
    use x11rb::connection::Connection as _;

    use super::*;
    use crate::linux::testing::open_window;

    #[test]
    fn a_window_is_kept_over_its_parent_and_a_parent_that_went_is_an_error() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let [window, parent, gone] = [(); 3].map(|()| open_window(&connection, root));
        let destroyed = connection.destroy_window(gone).unwrap();
        destroyed.check().unwrap();
        let kept_over = || {
            let kind = AtomEnum::WM_TRANSIENT_FOR;
            let asked = connection.get_property(false, window, kind, AtomEnum::WINDOW, 0, 1);
            let reply = asked.unwrap().reply().unwrap();
            reply.value32().and_then(|mut parents| parents.next())
        };
        assert!(keep_over(window, gone).is_err());
        assert_eq!(kept_over(), None);
        keep_over(window, parent).unwrap();
        assert_eq!(kept_over(), Some(parent));
    }
}
