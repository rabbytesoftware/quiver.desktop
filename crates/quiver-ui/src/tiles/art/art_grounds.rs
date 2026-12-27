use std::rc::Rc;

use gpui::{App, Global, SharedString};
use quiver_theme::art::ArtGround;

use crate::tiles::art::icon_reader::IconReader;

pub struct ArtGrounds(Rc<dyn IconReader>);

impl Global for ArtGrounds {}

impl ArtGrounds {
    pub fn install(
        reader: impl IconReader + 'static,
        cx: &mut App,
    ) {
        cx.set_global(Self(Rc::new(reader)));
    }

    pub(crate) fn of(
        hue: f32,
        icon: Option<&SharedString>,
        cx: &App,
    ) -> ArtGround {
        let Some(Self(reader)) = cx.try_global::<Self>() else {
            return ArtGround::OfHue(hue);
        };
        reader.ground(hue, icon, cx)
    }

    pub(crate) fn look_at(
        icon: &SharedString,
        cx: &mut App,
    ) {
        let reader = cx
            .try_global::<Self>()
            .map(|Self(reader)| Rc::clone(reader));
        if let Some(reader) = reader {
            reader.look_at(icon, cx);
        }
    }
}
