use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{ConnectionExt as _, CreateWindowAux, Window, WindowClass};
use x11rb::rust_connection::RustConnection;

const SIDE: u16 = 9;

pub(super) fn open_window(
    connection: &RustConnection,
    parent: Window,
) -> Window {
    let window = connection.generate_id().unwrap();
    let (class, look) = (WindowClass::INPUT_ONLY, CreateWindowAux::new());
    connection
        .create_window(0, window, parent, 0, 0, SIDE, SIDE, 0, class, 0, &look)
        .unwrap()
        .check()
        .unwrap();
    window
}
