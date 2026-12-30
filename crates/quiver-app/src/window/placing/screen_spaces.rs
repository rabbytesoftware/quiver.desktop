use std::rc::Rc;

use gpui::{App, Global};
use quiver_platform::placement::{Frame, Space};

pub struct ScreenSpaces(Rc<dyn Fn(u32, Frame) -> quiver_platform::Result<Space>>);

impl Global for ScreenSpaces {}

impl ScreenSpaces {
    pub fn install(
        cx: &mut App,
        space_of: impl Fn(u32, Frame) -> quiver_platform::Result<Space> + 'static,
    ) {
        cx.set_global(Self(Rc::new(space_of)));
    }

    pub(super) fn of(
        display: u32,
        whole: Frame,
        cx: &App,
    ) -> Space {
        let Some(spaces) = cx.try_global::<Self>() else {
            return Space::default();
        };
        (spaces.0)(display, whole)
            .inspect_err(|error| log::warn!("could not read what is free of a screen: {error}"))
            .unwrap_or_default()
    }
}
