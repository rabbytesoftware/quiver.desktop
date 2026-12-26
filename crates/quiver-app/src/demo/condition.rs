use quiver_state::domain::{ConnectionStatus, DownloadQueue, Home, LOCAL_CONNECTION_ID};
use quiver_state::queries::Query;

use crate::model::AppModel;

const CONDITION: &str = "QUIVER_DEMO_STATE";
const REASON: &str = "quiver.core did not answer.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Empty,
    Loading,
    Failed,
    Unreachable,
}

impl Condition {
    pub fn from_environment() -> Option<Self> {
        Self::named(&std::env::var(CONDITION).ok()?)
    }

    fn named(name: &str) -> Option<Self> {
        match name {
            "empty" => Some(Self::Empty),
            "loading" => Some(Self::Loading),
            "failed" => Some(Self::Failed),
            "unreachable" => Some(Self::Unreachable),
            _ => None,
        }
    }

    pub fn read_as<T: Clone + PartialEq>(
        self,
        query: &Query<T>,
        nothing: Option<T>,
    ) {
        query.store().update(|read| match self {
            Self::Empty => read.data = nothing,
            Self::Loading => read.loading = true,
            Self::Failed | Self::Unreachable => read.error = Some(REASON.into()),
        });
    }

    pub(super) fn show(
        self,
        model: &AppModel,
    ) {
        self.read_as(&model.home, Some(Home::default()));
        let services = &model.services;
        match self {
            Self::Empty => {
                let nothing = DownloadQueue::default();
                services.arrows.set_catalog(&[]);
                services.downloads.set_queue(LOCAL_CONNECTION_ID, nothing);
            }
            Self::Loading => {}
            Self::Failed => {
                services.arrows.set_catalog_error();
                services.downloads.read_failed(LOCAL_CONNECTION_ID);
            }
            Self::Unreachable => {
                services.status.set_status(ConnectionStatus::Disconnected);
                services.arrows.set_catalog_error();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_is_asked_for_by_its_name() {
        let named = ["empty", "loading", "failed", "unreachable", "else"].map(Condition::named);
        let wanted = [
            Some(Condition::Empty),
            Some(Condition::Loading),
            Some(Condition::Failed),
            Some(Condition::Unreachable),
            None,
        ];
        assert_eq!(named, wanted);
    }

    #[test]
    fn a_read_is_left_as_the_state_says() {
        for (condition, wanted) in [
            (Condition::Empty, (Some(0), false, false)),
            (Condition::Loading, (None, false, true)),
            (Condition::Failed, (None, true, false)),
            (Condition::Unreachable, (None, true, false)),
        ] {
            let query = Query::default();
            condition.read_as(&query, Some(0));
            let read = query.snapshot();
            let found = (read.data, read.error.is_some(), read.loading);
            assert_eq!(found, wanted, "{condition:?}");
        }
    }
}
