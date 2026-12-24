use x11rb::connection::Connection as _;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
use x11rb::protocol::ErrorKind;
use x11rb::rust_connection::RustConnection;

use crate::{Error, Result};

const DEEPEST: usize = 4;
const OWNER: &[u8] = b"_NET_WM_PID";

pub struct ProcessWindows {
    connection: RustConnection,
    root: u32,
    owner_atom: u32,
}

impl ProcessWindows {
    pub fn on_the_screen() -> Result<Self> {
        let (connection, screen) = RustConnection::connect(None).map_err(failed)?;
        let root = connection.setup().roots[screen].root;
        let atom = connection.intern_atom(false, OWNER).map_err(failed)?;
        let owner_atom = atom.reply().map_err(failed)?.atom;
        Ok(Self {
            connection,
            root,
            owner_atom,
        })
    }

    pub fn own(&self) -> Result<Vec<u32>> {
        self.own_below(vec![self.root])
    }

    pub fn biggest_except(
        &self,
        known: &[u32],
    ) -> Result<Option<u32>> {
        let mut biggest = None;
        for window in self.own()? {
            if known.contains(&window) {
                continue;
            }
            biggest = biggest.max(self.area(window)?.map(|area| (area, window)));
        }
        Ok(biggest.map(|(_, window)| window))
    }

    fn own_below(
        &self,
        tops: Vec<u32>,
    ) -> Result<Vec<u32>> {
        let own_process = std::process::id();
        let mut level = tops;
        let mut own = Vec::new();
        for _ in 0..DEEPEST {
            level = self.children_of_all(&level)?;
            for window in &level {
                if self.owner(*window)? != Some(own_process) {
                    continue;
                }
                own.push(*window);
            }
        }
        Ok(own)
    }

    fn children_of_all(
        &self,
        windows: &[u32],
    ) -> Result<Vec<u32>> {
        let mut children = Vec::new();
        for window in windows {
            let tree = self.connection.query_tree(*window).map_err(failed)?;
            let tree = unless_gone(tree.reply())?;
            children.extend(tree.into_iter().flat_map(|tree| tree.children));
        }
        Ok(children)
    }

    fn owner(
        &self,
        window: u32,
    ) -> Result<Option<u32>> {
        let owner = self
            .connection
            .get_property(false, window, self.owner_atom, AtomEnum::CARDINAL, 0, 1)
            .map_err(failed)?;
        let owner = unless_gone(owner.reply())?;
        Ok(owner.and_then(|owner| owner.value32()?.next()))
    }

    fn area(
        &self,
        window: u32,
    ) -> Result<Option<u32>> {
        let geometry = self.connection.get_geometry(window).map_err(failed)?;
        let geometry = unless_gone(geometry.reply())?;
        Ok(geometry.map(|geometry| u32::from(geometry.width) * u32::from(geometry.height)))
    }
}

fn unless_gone<T>(answer: std::result::Result<T, ReplyError>) -> Result<Option<T>> {
    match answer {
        Ok(answer) => Ok(Some(answer)),
        Err(ReplyError::X11Error(refusal)) if is_about_a_window(refusal.error_kind) => Ok(None),
        Err(error) => Err(failed(error)),
    }
}

fn is_about_a_window(kind: ErrorKind) -> bool {
    matches!(kind, ErrorKind::Window | ErrorKind::Drawable)
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::ProcessWindows(error.to_string())
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::{CreateWindowAux, PropMode, WindowClass};
    use x11rb::wrapper::ConnectionExt as _;
    use x11rb::COPY_FROM_PARENT;

    use super::*;

    fn opened(
        screen: &ProcessWindows,
        side: u16,
    ) -> u32 {
        let connection = &screen.connection;
        let window = connection.generate_id().expect("an id");
        connection
            .create_window(
                0,
                window,
                screen.root,
                0,
                0,
                side,
                side,
                0,
                WindowClass::INPUT_ONLY,
                COPY_FROM_PARENT,
                &CreateWindowAux::new(),
            )
            .expect("ask for a window")
            .check()
            .expect("a window");
        connection
            .change_property32(
                PropMode::REPLACE,
                window,
                screen.owner_atom,
                AtomEnum::CARDINAL,
                &[std::process::id()],
            )
            .expect("say whose it is")
            .check()
            .expect("its owner");
        window
    }

    #[test]
    fn a_window_that_vanished_meanwhile_is_passed_over() {
        let screen = ProcessWindows::on_the_screen().expect("an X server");
        let small = opened(&screen, 10);
        let big = opened(&screen, 20);
        let own = screen.own().expect("its windows");
        assert!(own.contains(&small) && own.contains(&big), "{own:?}");
        assert_eq!(screen.biggest_except(&[small]).expect("one"), Some(big));

        let gone = big;
        screen
            .connection
            .destroy_window(gone)
            .expect("ask")
            .check()
            .expect("gone");
        assert_eq!(screen.owner(gone).expect("no fault"), None);
        assert_eq!(screen.area(gone).expect("no fault"), None);
        let below = screen.own_below(vec![gone, screen.root]);
        assert_eq!(below.expect("no fault"), [small]);
        assert_eq!(screen.biggest_except(&[]).expect("one"), Some(small));
    }
}
