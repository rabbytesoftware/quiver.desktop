use x11rb::atom_manager;
use x11rb::connection::Connection as _;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as _, Window};
use x11rb::rust_connection::RustConnection;

const ANY_LENGTH: u32 = u32::MAX;

atom_manager! {
    Atoms: AtomsCookie {
        _NET_CLIENT_LIST,
        _NET_WM_PID,
        _NET_WM_STATE,
        _NET_WM_STATE_HIDDEN,
    }
}

struct Screen {
    connection: RustConnection,
    root: Window,
    atoms: Atoms,
}

impl Screen {
    fn connect() -> Option<Self> {
        let (connection, number) = RustConnection::connect(None).ok()?;
        let root = connection.setup().roots.get(number)?.root;
        let atoms = Atoms::new(&connection).ok()?.reply().ok()?;
        Some(Self {
            connection,
            root,
            atoms,
        })
    }

    fn read(
        &self,
        window: Window,
        property: Atom,
        kind: AtomEnum,
    ) -> Result<Vec<u32>, ReplyError> {
        let reply = self
            .connection
            .get_property(false, window, property, kind, 0, ANY_LENGTH)?
            .reply()?;
        Ok(reply.value32().into_iter().flatten().collect())
    }

    fn is_of(
        &self,
        window: Window,
        process: u32,
    ) -> bool {
        self.read(window, self.atoms._NET_WM_PID, AtomEnum::CARDINAL)
            .is_ok_and(|owner| owner == [process])
    }

    fn is_hidden(
        &self,
        window: Window,
    ) -> bool {
        self.read(window, self.atoms._NET_WM_STATE, AtomEnum::ATOM)
            .is_ok_and(|states| states.contains(&self.atoms._NET_WM_STATE_HIDDEN))
    }
}

pub(super) fn is_any_in_sight() -> Option<bool> {
    let screen = Screen::connect()?;
    let shown = screen
        .read(screen.root, screen.atoms._NET_CLIENT_LIST, AtomEnum::WINDOW)
        .ok()?;
    let ours = shown
        .into_iter()
        .filter(|window| screen.is_of(*window, std::process::id()));
    one_is_in_sight(ours.map(|window| screen.is_hidden(window)))
}

fn one_is_in_sight(hidden: impl Iterator<Item = bool>) -> Option<bool> {
    hidden.fold(None, |seen, is_hidden| {
        Some(seen.unwrap_or(false) || !is_hidden)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_window_in_sight_is_enough_and_without_windows_nothing_is_known() {
        for (hidden, wanted) in [
            ([].as_slice(), None),
            (&[true, true], Some(false)),
            (&[true, false], Some(true)),
            (&[false, true], Some(true)),
        ] {
            assert_eq!(one_is_in_sight(hidden.iter().copied()), wanted);
        }
    }
}
