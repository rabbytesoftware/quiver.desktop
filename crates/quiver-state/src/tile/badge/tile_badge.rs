use super::TileBadgeKind;
use crate::arrow_details::StatusGlyph;
use crate::i18n::{en::design, Translator};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TileBadge {
    pub kind: TileBadgeKind,
    pub glyph: Option<StatusGlyph>,
}

impl TileBadge {
    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        let label = match &self.kind {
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
            TileBadgeKind::Job(job) => return job.text(tr),
            TileBadgeKind::Custom(text) => return text.clone(),
        };
        tr.t(label)
    }

    pub fn kept_end(
        &self,
        tr: &Translator,
    ) -> Option<String> {
        match &self.kind {
            TileBadgeKind::Job(job) => job.kept_end(tr),
            _ => None,
        }
    }
}
