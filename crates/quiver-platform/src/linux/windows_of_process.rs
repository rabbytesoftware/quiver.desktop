use std::error::Error;

use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

const MAX_DEPTH: u8 = 4;

#[must_use]
pub fn windows_of_this_process() -> Option<Vec<u32>> {
    Some(of_this_process()?.all())
}

#[must_use]
pub fn biggest_window_except(known: &[u32]) -> Option<u32> {
    let windows = of_this_process()?;
    windows
        .all()
        .into_iter()
        .filter(|window| !known.contains(window))
        .max_by_key(|window| windows.area(*window))
}

fn of_this_process() -> Option<WindowsOfProcess> {
    WindowsOfProcess::connect(std::process::id())
        .inspect_err(|error| log::warn!("the X server doesn't say which windows are ours: {error}"))
        .ok()
}

struct WindowsOfProcess {
    connection: RustConnection,
    root: Window,
    pid_atom: u32,
    pid: u32,
}

impl WindowsOfProcess {
    fn connect(pid: u32) -> Result<Self, Box<dyn Error>> {
        let (connection, screen) = RustConnection::connect(None)?;
        let root = connection.setup().roots[screen].root;
        let pid_atom = connection.intern_atom(false, b"_NET_WM_PID")?.reply()?.atom;
        Ok(Self {
            connection,
            root,
            pid_atom,
            pid,
        })
    }

    fn all(&self) -> Vec<Window> {
        let mut level = self.children(self.root);
        let mut found = level.clone();
        for _ in 1..MAX_DEPTH {
            level = level
                .iter()
                .flat_map(|window| self.children(*window))
                .collect();
            found.extend(&level);
        }
        found.retain(|window| self.owns(*window));
        found
    }

    fn children(
        &self,
        window: Window,
    ) -> Vec<Window> {
        let asked = self.connection.query_tree(window).ok();
        let tree = asked.and_then(|asked| asked.reply().ok());
        tree.map(|tree| tree.children).unwrap_or_default()
    }

    fn owns(
        &self,
        window: Window,
    ) -> bool {
        let asked =
            self.connection
                .get_property(false, window, self.pid_atom, AtomEnum::CARDINAL, 0, 1);
        let owner = asked.ok().and_then(|asked| asked.reply().ok());
        owner.and_then(|owner| owner.value32()?.next()) == Some(self.pid)
    }

    fn area(
        &self,
        window: Window,
    ) -> Option<u32> {
        let size = self.connection.get_geometry(window).ok()?.reply().ok()?;
        Some(u32::from(size.width) * u32::from(size.height))
    }
}

#[cfg(test)]
mod tests {
    use x11rb::protocol::xproto::{CreateWindowAux, PropMode, WindowClass};
    use x11rb::wrapper::ConnectionExt as _;

    use super::*;

    const NOBODY: u32 = u32::MAX;

    fn open(
        windows: &WindowsOfProcess,
        size: u16,
    ) -> Window {
        let connection = &windows.connection;
        let window = connection.generate_id().unwrap();
        connection
            .create_window(
                0,
                window,
                windows.root,
                0,
                0,
                size,
                size,
                0,
                WindowClass::INPUT_ONLY,
                0,
                &CreateWindowAux::new(),
            )
            .unwrap()
            .check()
            .unwrap();
        connection
            .change_property32(
                PropMode::REPLACE,
                window,
                windows.pid_atom,
                AtomEnum::CARDINAL,
                &[windows.pid],
            )
            .unwrap()
            .check()
            .unwrap();
        window
    }

    #[test]
    fn a_process_finds_its_windows_and_one_that_went_meanwhile_stops_nothing() {
        let windows = WindowsOfProcess::connect(NOBODY).unwrap();
        let (small, big) = (open(&windows, 10), open(&windows, 20));
        assert_eq!(windows.all(), [small, big]);
        assert_eq!(
            [small, big].map(|one| windows.area(one)),
            [Some(100), Some(400)]
        );

        let gone = windows.connection.destroy_window(small).unwrap();
        gone.check().unwrap();
        assert!(!windows.owns(small));
        assert!(windows.children(small).is_empty());
        assert_eq!(windows.area(small), None);
        assert_eq!(windows.all(), [big]);
    }
}
