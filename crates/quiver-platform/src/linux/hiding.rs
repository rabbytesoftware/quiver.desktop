use x11rb::connection::Connection as _;
use x11rb::cookie::{Cookie, VoidCookie};
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{
    ConnectionExt as _, EventMask, UnmapNotifyEvent, UNMAP_NOTIFY_EVENT,
};
use x11rb::rust_connection::RustConnection;

use super::x_error::x_error;
use crate::Result;

pub fn hide_window(window: u32) -> Result<()> {
    let (connection, _) = RustConnection::connect(None).map_err(x_error)?;
    connection
        .unmap_window(window)
        .map_err(ReplyError::from)
        .and_then(VoidCookie::check)
        .map_err(x_error)?;
    withdraw(&connection, window)
}

fn withdraw(
    connection: &RustConnection,
    window: u32,
) -> Result<()> {
    let place = connection
        .get_geometry(window)
        .map_err(ReplyError::from)
        .and_then(Cookie::reply)
        .map_err(x_error)?;
    let withdrawn = UnmapNotifyEvent {
        response_type: UNMAP_NOTIFY_EVENT,
        event: place.root,
        window,
        ..UnmapNotifyEvent::default()
    };
    let hears = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    connection
        .send_event(false, place.root, hears, withdrawn)
        .map_err(ReplyError::from)
        .and_then(VoidCookie::check)
        .map_err(x_error)?;
    connection.flush().map_err(x_error)
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::{ChangeWindowAttributesAux, MapState};
    use x11rb::protocol::Event;

    use super::*;
    use crate::linux::testing::open_window;

    const SENT_BY_A_PROGRAM: u8 = 0x80;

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

    #[test]
    fn a_minimised_window_which_is_unmapped_already_is_withdrawn_too() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let window = open_window(&connection, root);
        let hears = ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY);
        connection
            .change_window_attributes(root, &hears)
            .unwrap()
            .check()
            .unwrap();
        hide_window(window).unwrap();
        connection.get_input_focus().unwrap().reply().unwrap();
        let heard = std::iter::from_fn(|| connection.poll_for_event().unwrap());
        let told: Vec<_> = heard
            .filter_map(|event| match event {
                Event::UnmapNotify(told) if told.window == window => Some(told),
                _ => None,
            })
            .map(|told| (told.response_type, told.event))
            .collect();
        assert_eq!(told, [(UNMAP_NOTIFY_EVENT | SENT_BY_A_PROGRAM, root)]);
    }
}
