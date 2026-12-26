use gpui::{Context, SharedString};
use quiver_state::namespace::bare_namespace;
use quiver_ui::{ArtLook, FlightWay, Perch, Place, Trip};

use super::opened_card::OpenedCard;
use crate::model::app_model::arrival_at;
use crate::model::{AppModel, Route};

pub fn banner_place(arrow: &str) -> SharedString {
    format!("arrow.hero:{arrow}").into()
}

fn place_of_banner(arrow: &str) -> Place {
    let banner = banner_place(arrow);
    Place::new(banner.clone(), banner)
}

fn place_of_card(arrow: &str) -> Place {
    Place::new(arrow.to_owned(), bare_namespace(arrow).to_owned())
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
        let place = place_of_card(&card.opens);
        self.flight.perch(card.place.clone(), place, card.look)
    }

    pub fn perch_of_banner(
        &self,
        arrow: &str,
    ) -> Perch {
        let (name, place) = (banner_place(arrow), place_of_banner(arrow));
        self.flight.perch(name, place, ArtLook::Banner)
    }

    pub fn open_card(
        &mut self,
        card: OpenedCard,
        cx: &mut Context<Self>,
    ) {
        let page = card.page();
        if !self.is_open_to(&page) {
            return;
        }
        self.turn_overview(arrival_at(&page), cx);
        if *self.route() == page {
            return;
        }
        let banner = place_of_banner(&card.opens);
        let trip = Trip::new(card.place.clone(), banner, FlightWay::Outward);
        self.visit(card, cx);
        self.flight.take_off(trip);
    }

    pub(in crate::model) fn fly_home(
        &self,
        left: &Route,
    ) {
        if self.route().arrow_namespace().is_some() {
            return;
        }
        if let Some(arrow) = left.arrow_namespace() {
            let trip = Trip::new(banner_place(arrow), place_of_card(arrow), FlightWay::Back);
            self.flight.take_off(trip);
        }
    }
}
