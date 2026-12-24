use std::ops::RangeInclusive;
use std::os::fd::{AsRawFd as _, RawFd};

use x11rb::connection::Connection as _;
use x11rb::cookie::VoidCookie;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{
    ConnectionExt as _, CreateWindowAux, EventMask, Window, WindowClass,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use super::x_error::x_error;
use crate::Result;

const POINTER_BUTTONS: RangeInclusive<u8> = 1..=3;
const LARGER_THAN_ANY_WINDOW: u16 = i16::MAX as u16;

#[derive(Debug)]
pub struct WindowShield {
    connection: RustConnection,
}

impl WindowShield {
    pub fn over(window: u32) -> Result<Self> {
        let (connection, _) = RustConnection::connect(None).map_err(x_error)?;
        cover(&connection, window)?;
        Ok(Self { connection })
    }

    pub fn descriptor(&self) -> RawFd {
        self.connection.stream().as_raw_fd()
    }

    pub fn take_clicks(&self) -> Result<usize> {
        let mut clicks = 0;
        while let Some(event) = self.connection.poll_for_event().map_err(x_error)? {
            clicks += usize::from(is_a_click(&event));
        }
        Ok(clicks)
    }
}

fn is_a_click(event: &Event) -> bool {
    match event {
        Event::ButtonPress(press) => POINTER_BUTTONS.contains(&press.detail),
        _ => false,
    }
}

fn cover(
    connection: &RustConnection,
    window: Window,
) -> Result<Window> {
    let shield = connection.generate_id().map_err(x_error)?;
    let kept = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION;
    let look = CreateWindowAux::new()
        .do_not_propogate_mask(kept)
        .event_mask(EventMask::BUTTON_PRESS);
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
        )
        .map_err(ReplyError::from)
        .and_then(VoidCookie::check)
        .map_err(x_error)?;
    connection
        .map_window(shield)
        .map_err(ReplyError::from)
        .and_then(VoidCookie::check)
        .map_err(x_error)?;
    Ok(shield)
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::ButtonPressEvent;

    use super::*;
    use crate::linux::testing::open_window;

    #[test]
    fn a_shield_lies_over_everything_in_its_window() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let window = open_window(&connection, root);
        let page = open_window(&connection, window);
        let shield = cover(&connection, window).unwrap();
        let tree = connection.query_tree(window).unwrap().reply().unwrap();
        assert_eq!(tree.children, [page, shield]);
        let look = connection.get_window_attributes(shield).unwrap();
        let kept = look.reply().unwrap().do_not_propagate_mask;
        let clicks = EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE;
        assert_eq!(kept, clicks | EventMask::POINTER_MOTION);
    }

    #[test]
    fn a_shield_hears_the_clicks_it_takes_and_not_the_wheel() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let window = open_window(&connection, connection.setup().roots[screen].root);
        let shield = WindowShield::over(window).unwrap();
        let tree = connection.query_tree(window).unwrap().reply().unwrap();
        assert_eq!(shield.take_clicks().unwrap(), 0);
        for button in 1..=7 {
            let press = ButtonPressEvent {
                response_type: x11rb::protocol::xproto::BUTTON_PRESS_EVENT,
                detail: button,
                event: tree.children[0],
                ..ButtonPressEvent::default()
            };
            connection
                .send_event(false, tree.children[0], EventMask::BUTTON_PRESS, press)
                .unwrap()
                .check()
                .unwrap();
        }
        shield
            .connection
            .get_input_focus()
            .unwrap()
            .reply()
            .unwrap();
        assert_eq!(shield.take_clicks().unwrap(), 3);
    }

    #[test]
    fn a_window_that_is_gone_has_no_shield() {
        assert!(WindowShield::over(u32::MAX).is_err());
    }
}
