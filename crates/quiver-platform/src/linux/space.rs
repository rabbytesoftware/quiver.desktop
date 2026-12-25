use x11rb::connection::Connection as _;
use x11rb::cookie::Cookie;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

use super::x_error::x_error;
use crate::placement::{Edges, Frame, Space};
use crate::Result;

const AREA: usize = 4;
const MOST_NUMBERS: u32 = 4096;

pub fn space_of(
    display: u32,
    whole: Frame,
) -> Result<Space> {
    let (connection, first) = RustConnection::connect(None).map_err(x_error)?;
    let roots = &connection.setup().roots;
    let screen = roots.get(display as usize).unwrap_or(&roots[first]);
    let scale = f64::from(screen.width_in_pixels) / whole.width;
    let server = Asked {
        connection: &connection,
    };
    server.space_told_on(screen.root, scale)
}

struct Asked<'a> {
    connection: &'a RustConnection,
}

impl Asked<'_> {
    fn space_told_on(
        &self,
        root: Window,
        scale: f64,
    ) -> Result<Space> {
        let areas = self.numbers(root, "_NET_WORKAREA")?;
        let desktop = self.numbers(root, "_NET_CURRENT_DESKTOP")?;
        let desktop = desktop.first().copied().unwrap_or_default();
        Ok(Space {
            work_area: area_of(&areas, desktop, scale),
            around: widest(&self.frames_of_others(root)?, scale),
        })
    }

    fn numbers(
        &self,
        window: Window,
        property: &str,
    ) -> Result<Vec<u32>> {
        let connection = self.connection;
        let atom = connection
            .intern_atom(false, property.as_bytes())
            .map_err(ReplyError::from)
            .and_then(Cookie::reply)
            .map_err(x_error)?
            .atom;
        let read = connection
            .get_property(false, window, atom, AtomEnum::ANY, 0, MOST_NUMBERS)
            .map_err(ReplyError::from)
            .and_then(Cookie::reply)
            .map_err(x_error)?;
        let numbers = read.value32().map(Iterator::collect);
        Ok(numbers.unwrap_or_default())
    }

    fn frames_of_others(
        &self,
        root: Window,
    ) -> Result<Vec<Vec<u32>>> {
        let windows = self.numbers(root, "_NET_CLIENT_LIST")?;
        let frames = windows.into_iter().filter_map(|window| {
            self.numbers(window, "_NET_FRAME_EXTENTS")
                .inspect_err(|error| log::debug!("a window without a frame: {error}"))
                .ok()
        });
        Ok(frames.collect())
    }
}

fn signed(number: u32) -> f64 {
    f64::from(number as i32)
}

fn area_of(
    areas: &[u32],
    desktop: u32,
    scale: f64,
) -> Option<Frame> {
    let (areas, _) = areas.as_chunks::<AREA>();
    let area = areas.get(desktop as usize)?;
    Some(Frame {
        x: signed(area[0]) / scale,
        y: signed(area[1]) / scale,
        width: signed(area[2]) / scale,
        height: signed(area[3]) / scale,
    })
}

fn widest(
    frames: &[Vec<u32>],
    scale: f64,
) -> Edges {
    let side = |at: usize| {
        let sides = frames.iter().filter_map(|frame| frame.get(at));
        f64::from(sides.copied().max().unwrap_or_default()) / scale
    };
    Edges {
        left: side(0),
        right: side(1),
        top: side(2),
        bottom: side(3),
    }
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::PropMode;
    use x11rb::wrapper::ConnectionExt as _;

    use super::*;
    use crate::linux::testing::open_window;

    fn write(
        connection: &RustConnection,
        window: Window,
        property: &str,
        numbers: &[u32],
    ) {
        let named = connection.intern_atom(false, property.as_bytes()).unwrap();
        let property = named.reply().unwrap().atom;
        let (replace, kind) = (PropMode::REPLACE, AtomEnum::CARDINAL);
        let written = connection.change_property32(replace, window, property, kind, numbers);
        written.unwrap().check().unwrap();
    }

    #[test]
    fn what_the_window_manager_says_is_read_from_the_window_it_says_it_on() {
        let (connection, screen) = RustConnection::connect(None).unwrap();
        let root = connection.setup().roots[screen].root;
        let desktop = open_window(&connection, root);
        let shown = open_window(&connection, desktop);
        let server = Asked {
            connection: &connection,
        };
        let nothing_said = server.space_told_on(desktop, 2.0).unwrap();
        assert_eq!(nothing_said, Space::default());

        write(&connection, shown, "_NET_FRAME_EXTENTS", &[2, 2, 40, 10]);
        for (property, numbers) in [
            (
                "_NET_WORKAREA",
                [0, 0, 600, 440, 0, 20, 600, 400].as_slice(),
            ),
            ("_NET_CURRENT_DESKTOP", &[1]),
            ("_NET_CLIENT_LIST", &[shown]),
        ] {
            write(&connection, desktop, property, numbers);
        }
        let wanted = Space {
            work_area: Some(Frame {
                x: 0.0,
                y: 10.0,
                width: 300.0,
                height: 200.0,
            }),
            around: Edges {
                left: 1.0,
                top: 20.0,
                right: 1.0,
                bottom: 5.0,
            },
        };
        assert_eq!(server.space_told_on(desktop, 2.0).unwrap(), wanted);
    }

    #[test]
    fn the_work_area_is_the_one_of_the_desktop_that_is_shown() {
        let areas = [0, 30, 2560, 1410, 0, 60, 2560, 1380];
        let frame = |y: f64, height: f64| Frame {
            x: 0.0,
            y,
            width: 1280.0,
            height,
        };
        for (desktop, wanted) in [
            (0, Some(frame(15.0, 705.0))),
            (1, Some(frame(30.0, 690.0))),
            (2, None),
        ] {
            assert_eq!(area_of(&areas, desktop, 2.0), wanted, "{desktop}");
        }
    }

    #[test]
    fn the_frame_is_the_widest_of_the_windows_that_are_there() {
        let frames = [vec![1, 1, 24, 5], vec![], vec![0, 0, 30, 0]];
        let wanted = Edges {
            left: 1.0,
            top: 30.0,
            right: 1.0,
            bottom: 5.0,
        };
        assert_eq!(widest(&frames, 1.0), wanted);
        assert_eq!(widest(&[], 1.0), Edges::default());
    }
}
