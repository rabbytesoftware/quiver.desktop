use gpui::{Context, SharedString};
use quiver_ui::{ArtLook, FlightWay, FlyingArt, Trip};

use super::opened_card::OpenedCard;
use crate::model::AppModel;

pub fn banner_place(arrow: &str) -> SharedString {
    format!("arrow.hero:{arrow}").into()
}

impl AppModel {
    pub fn open_card(
        &mut self,
        card: OpenedCard,
        cx: &mut Context<Self>,
    ) {
        let opened = card.clone();
        if self.visit(card, cx) {
            self.fly(&opened, FlightWay::Outward);
        }
    }

    pub(in crate::model) fn fly(
        &self,
        card: &OpenedCard,
        way: FlightWay,
    ) {
        let banner = banner_place(&card.opens);
        let (from, to, looks) = match way {
            FlightWay::Outward => (&card.place, &banner, [card.look, ArtLook::Banner]),
            FlightWay::Back => (&banner, &card.place, [ArtLook::Banner, card.look]),
        };
        let Some(from) = self.flight.place_of(from) else {
            return;
        };
        let art = card.art.clone();
        let draw = move |share, size| FlyingArt::new(art.clone(), looks, share, size);
        self.flight.take_off(Trip::new(from, to, way, draw));
    }
}
