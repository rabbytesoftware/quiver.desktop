use crate::domain::{ArrowEntry, ConnectionStatus};
use crate::store::{ArrowStore, CatalogStatus};

#[derive(Debug, Clone, PartialEq)]
pub enum CoreView {
    Away,
    Here(Vec<ArrowEntry>),
}

impl CoreView {
    pub fn of(
        status: ConnectionStatus,
        arrows: &ArrowStore,
    ) -> Self {
        match (status, arrows.catalog()) {
            (ConnectionStatus::Ready, CatalogStatus::Ready) => Self::Here(arrows.entries()),
            _ => Self::Away,
        }
    }

    pub(super) fn entry(
        &self,
        arrow: &str,
    ) -> Option<&ArrowEntry> {
        match self {
            Self::Away => None,
            Self::Here(entries) => entries.iter().find(|entry| entry.namespace == arrow),
        }
    }
}
