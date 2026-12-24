use super::opened_card::OpenedCard;
use super::route::Route;

#[derive(Debug)]
pub(super) struct Visit {
    pub(super) route: Route,
    pub(super) card: Option<OpenedCard>,
}

impl From<Route> for Visit {
    fn from(route: Route) -> Self {
        Self { route, card: None }
    }
}

impl From<OpenedCard> for Visit {
    fn from(card: OpenedCard) -> Self {
        Self {
            route: card.page(),
            card: Some(card),
        }
    }
}
