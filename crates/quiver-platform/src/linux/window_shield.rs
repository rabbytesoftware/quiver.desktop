use x11rb::connection::Connection as _;
use x11rb::errors::ReplyOrIdError;
use x11rb::protocol::xproto::{
    ConnectionExt as _, CreateWindowAux, EventMask, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;

const LARGER_THAN_ANY_WINDOW: u16 = i16::MAX as u16;

#[derive(Debug)]
pub struct WindowShield {
    _connection: RustConnection,
}

impl WindowShield {
    #[must_use]
    pub fn over(window: u32) -> Option<Self> {
        let (connection, _) = RustConnection::connect(None)
            .inspect_err(|error| log::warn!("nothing keeps clicks from a window: {error}"))
            .ok()?;
        cover(&connection, window)
            .inspect_err(|error| log::warn!("nothing keeps clicks from a window: {error}"))
            .ok()?;
        Some(Self {
            _connection: connection,
        })
    }
}

fn cover(
    connection: &RustConnection,
    window: Window,
) -> Result<Window, ReplyOrIdError> {
    let shield = connection.generate_id()?;
    let kept_away = EventMask::BUTTON_PRESS
        | EventMask::BUTTON_RELEASE
        | EventMask::POINTER_MOTION
        | EventMask::KEY_PRESS
        | EventMask::KEY_RELEASE;
    let look = CreateWindowAux::new().do_not_propogate_mask(kept_away);
    let (at, size) = (0, LARGER_THAN_ANY_WINDOW);
    connection
        .create_window(
            0,
            shield,
            window,
            at,
            at,
            size,
            size,
            0,
            WindowClass::INPUT_ONLY,
            0,
            &look,
        )?
        .check()?;
    connection.map_window(shield)?.check()?;
    Ok(shield)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shield_lies_over_everything_in_its_window_until_it_goes() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let [window, page] = [root, 0].map(|_| connection.generate_id().unwrap());
        for (one, parent) in [(window, root), (page, window)] {
            let class = WindowClass::INPUT_ONLY;
            connection
                .create_window(
                    0,
                    one,
                    parent,
                    0,
                    0,
                    9,
                    9,
                    0,
                    class,
                    0,
                    &CreateWindowAux::new(),
                )
                .unwrap()
                .check()
                .unwrap();
        }
        let children = || {
            let asked = connection.query_tree(window).unwrap();
            asked.reply().unwrap().children
        };
        let shield = cover(&connection, window).unwrap();
        assert_eq!(children(), [page, shield]);
        let look = connection.get_window_attributes(shield).unwrap();
        let kept_away = look.reply().unwrap().do_not_propagate_mask;
        assert!(kept_away.contains(EventMask::BUTTON_PRESS));
        assert!(WindowShield::over(window).is_some());
    }

    #[test]
    fn a_window_that_is_gone_has_no_shield() {
        assert!(WindowShield::over(u32::MAX).is_none());
    }
}
