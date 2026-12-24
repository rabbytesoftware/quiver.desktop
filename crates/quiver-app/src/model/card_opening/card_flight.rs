use gpui::{Context, SharedString};
use quiver_ui::{ArtLook, FlightWay, FlyingArt, Perch, Trip};

use super::opened_card::OpenedCard;
use crate::model::app_model::arrival_at;
use crate::model::AppModel;

pub fn banner_place(arrow: &str) -> SharedString {
    format!("arrow.hero:{arrow}").into()
}

fn card_place(arrow: &str) -> SharedString {
    format!("card:{arrow}").into()
}

impl AppModel {
    pub fn opened_card(&self) -> Option<&OpenedCard> {
        let host = self.services.host.id();
        self.history.opened_card().filter(|card| card.host == host)
    }

    pub fn perch_of(
        &self,
        card: &OpenedCard,
    ) -> Perch {
        let place = card_place(&card.opens);
        self.flight.perch(card.place.clone(), place, card.look)
    }

    pub fn perch_of_banner(
        &self,
        arrow: &str,
    ) -> Perch {
        let place = banner_place(arrow);
        self.flight.perch(place.clone(), place, ArtLook::Banner)
    }

    pub fn open_card(
        &mut self,
        card: OpenedCard,
        cx: &mut Context<Self>,
    ) {
        let page = card.page();
        self.turn_overview(arrival_at(&page), cx);
        if *self.route() == page {
            return;
        }
        self.visit(card.clone(), cx);
        self.fly(
            &card.place,
            banner_place(&card.opens),
            FlightWay::Outward,
            &card,
        );
    }

    pub(in crate::model) fn fly_home(
        &self,
        left: Option<OpenedCard>,
    ) {
        if let Some(card) = left {
            let banner = banner_place(&card.opens);
            self.fly(&banner, card_place(&card.opens), FlightWay::Back, &card);
        }
    }

    fn fly(
        &self,
        from: &str,
        to: SharedString,
        way: FlightWay,
        card: &OpenedCard,
    ) {
        let Some(bounds) = self.flight.place_of(from) else {
            return;
        };
        let begins_as = match way {
            FlightWay::Outward => card.look,
            FlightWay::Back => ArtLook::Banner,
        };
        let art = card.art.clone();
        let draw =
            move |look, share, size| FlyingArt::new(art.clone(), [begins_as, look], share, size);
        self.flight.take_off(Trip::new(bounds, to, way, draw));
    }
}
