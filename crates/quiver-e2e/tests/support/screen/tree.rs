use x11rb::cookie::Cookie;
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, MapState};
use x11rb::protocol::ErrorKind;
use x11rb::rust_connection::RustConnection;
use x11rb::x11_utils::TryParse;

use super::rect::Rect;
use crate::support::events::x_server::XServer;

const LONGEST_TITLE: u32 = 256;

pub struct Tree {
    server: XServer,
}

impl Tree {
    pub fn of_the_screen() -> Self {
        Self {
            server: XServer::connect(),
        }
    }

    pub fn all(&self) -> Vec<u32> {
        let mut windows = vec![self.server.root()];
        let mut read = 0;
        while let Some(window) = windows.get(read) {
            windows.extend(self.children(*window));
            read += 1;
        }
        windows
    }

    pub fn children(
        &self,
        window: u32,
    ) -> Vec<u32> {
        let tree = answer(self.connection().query_tree(window));
        tree.map(|tree| tree.children).unwrap_or_default()
    }

    pub fn title(
        &self,
        window: u32,
    ) -> Option<String> {
        let (name, any) = (AtomEnum::WM_NAME, AtomEnum::ANY);
        let asked = self
            .connection()
            .get_property(false, window, name, any, 0, LONGEST_TITLE);
        String::from_utf8(answer(asked)?.value).ok()
    }

    pub fn is_viewable(
        &self,
        window: u32,
    ) -> bool {
        answer(self.connection().get_window_attributes(window))
            .is_some_and(|seen| seen.map_state == MapState::VIEWABLE)
    }

    pub fn rect(
        &self,
        window: u32,
    ) -> Option<Rect> {
        let size = answer(self.connection().get_geometry(window))?;
        let root = self.server.root();
        let place = answer(self.connection().translate_coordinates(window, root, 0, 0))?;
        Some(Rect {
            x: place.dst_x.into(),
            y: place.dst_y.into(),
            width: size.width.into(),
            height: size.height.into(),
        })
    }

    fn connection(&self) -> &RustConnection {
        self.server.connection()
    }
}

fn answer<T: TryParse>(asked: Result<Cookie<'_, RustConnection, T>, ConnectionError>) -> Option<T> {
    match asked.expect("ask the X server").reply() {
        Ok(answer) => Some(answer),
        Err(ReplyError::X11Error(refusal)) if is_about_a_window(refusal.error_kind) => None,
        Err(error) => panic!("the X server: {error}"),
    }
}

fn is_about_a_window(kind: ErrorKind) -> bool {
    matches!(kind, ErrorKind::Window | ErrorKind::Drawable)
}
