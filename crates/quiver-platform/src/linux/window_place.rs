use x11rb::connection::Connection as _;
use x11rb::cookie::VoidCookie;
use x11rb::errors::ReplyError;
use x11rb::properties::{WmSizeHints, WmSizeHintsSpecification};
use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt as _, Gravity};
use x11rb::rust_connection::RustConnection;

use crate::{Error, Result};

#[derive(Debug)]
pub struct WindowPlace {
    connection: RustConnection,
    window: u32,
}

impl WindowPlace {
    pub fn of(window: u32) -> Result<Self> {
        let (connection, _) = RustConnection::connect(None).map_err(failed)?;
        Ok(Self { connection, window })
    }

    pub fn on_screen(&self) -> Result<(i32, i32)> {
        let geometry = self.connection.get_geometry(self.window).map_err(failed)?;
        let root = geometry.reply().map_err(failed)?.root;
        let place = self
            .connection
            .translate_coordinates(self.window, root, 0, 0)
            .map_err(failed)?
            .reply()
            .map_err(failed)?;
        Ok((place.dst_x.into(), place.dst_y.into()))
    }

    pub fn stand_at(
        &self,
        x: i32,
        y: i32,
    ) -> Result<()> {
        let asked = WmSizeHints {
            position: Some((WmSizeHintsSpecification::UserSpecified, x, y)),
            win_gravity: Some(Gravity::STATIC),
            ..self.hints()?
        };
        self.write(&asked)?;
        let place = ConfigureWindowAux::new().x(x).y(y);
        self.connection
            .configure_window(self.window, &place)
            .map_err(ReplyError::from)
            .and_then(VoidCookie::check)
            .map_err(failed)
    }

    pub fn renew_hints(&self) -> Result<()> {
        self.write(&self.hints()?)
    }

    fn hints(&self) -> Result<WmSizeHints> {
        let hints = WmSizeHints::get_normal_hints(&self.connection, self.window);
        let hints = hints.map_err(failed)?.reply().map_err(failed)?;
        Ok(hints.unwrap_or_default())
    }

    fn write(
        &self,
        hints: &WmSizeHints,
    ) -> Result<()> {
        hints
            .set_normal_hints(&self.connection, self.window)
            .map_err(ReplyError::from)
            .and_then(VoidCookie::check)
            .map_err(failed)?;
        self.connection.flush().map_err(failed)
    }
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::WindowPlace(error.to_string())
}
