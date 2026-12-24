use super::TileBadgeKind;
use crate::arrow_details::status::StatusGlyph;
use crate::i18n::{en::design, Key};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileBadge {
    pub kind: TileBadgeKind,
    pub glyph: Option<StatusGlyph>,
}

impl TileBadge {
    pub fn label(&self) -> Option<Key> {
        Some(match self.kind {
            TileBadgeKind::Running => design::TILE_RUNNING,
            TileBadgeKind::NeedsAttention => design::TILE_NEEDS_ATTENTION,
            TileBadgeKind::Updating => design::TILE_UPDATING,
            TileBadgeKind::Stopping => design::TILE_STOPPING,
            TileBadgeKind::Uninstalling => design::TILE_UNINSTALLING,
            TileBadgeKind::Installing => design::TILE_INSTALLING,
            TileBadgeKind::Working => design::TILE_WORKING,
            TileBadgeKind::Update => design::TILE_UPDATE,
            TileBadgeKind::Installed => design::TILE_INSTALLED,
            TileBadgeKind::NotInstalled => design::TILE_NOT_INSTALLED,
            TileBadgeKind::Job(job) => job.label(),
            TileBadgeKind::Custom(_) => return None,
        })
    }
}
