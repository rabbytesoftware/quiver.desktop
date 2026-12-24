use super::opened_card::OpenedCard;
use crate::model::Route;

#[derive(Debug)]
pub(in crate::model) struct Visit {
    pub(in crate::model) route: Route,
    pub(in crate::model) card: Option<OpenedCard>,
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
