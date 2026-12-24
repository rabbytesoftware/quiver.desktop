use gpui::{Context, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_ui::{ArtLook, FlightWay, FlyingArt, Perch, Trip};

use super::opened_card::OpenedCard;
use crate::model::app_model::arrival_at;
use crate::model::AppModel;

pub fn banner_place(arrow: &str) -> SharedString {
    format!("arrow.hero:{arrow}").into()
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
        let (name, place) = (card.place.clone(), card.opens.clone());
        self.flight.perch(name, place, card.look)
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
        let banner = banner_place(&card.opens);
        let lands_at = move |place: &str| place == banner.as_ref();
        self.fly(&card.place, lands_at, FlightWay::Outward, &card);
    }

    pub(in crate::model) fn fly_home(
        &self,
        left: Option<OpenedCard>,
    ) {
        let Some(card) = left else {
            return;
        };
        let is_kept = self.services.arrows.entry(&card.opens).is_some();
        let opens = card.opens.clone();
        let lands_at = move |place: &str| match is_kept {
            true => place == opens || place == bare_namespace(&opens),
            false => bare_namespace(place) == bare_namespace(&opens),
        };
        let banner = banner_place(&card.opens);
        self.fly(&banner, lands_at, FlightWay::Back, &card);
    }

    fn fly(
        &self,
        from: &str,
        lands_at: impl Fn(&str) -> bool + 'static,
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
        self.flight.take_off(Trip::new(bounds, lands_at, way, draw));
    }
}
