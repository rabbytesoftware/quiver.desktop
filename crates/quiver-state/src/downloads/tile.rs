use super::{DownloadCard, FinishedDownload};
use crate::domain::ArrowEntry;
use crate::tile::TileInput;

impl DownloadCard {
    pub fn tile(
        &self,
        row: Option<&ArrowEntry>,
    ) -> TileInput {
        let known = row.map(TileInput::from_arrow_entry);
        TileInput {
            version: self.version.clone(),
            icon: self.icon.clone(),
            banner: self.banner.clone(),
            ..known.unwrap_or_else(|| TileInput::arrow(&self.namespace, &self.name))
        }
    }
}

impl FinishedDownload {
    pub fn tile(
        &self,
        row: Option<&ArrowEntry>,
    ) -> TileInput {
        let known = row.map(TileInput::from_arrow_entry);
        TileInput {
            version: self.job.target_ref.clone(),
            icon: self.icon.clone(),
            banner: self.banner.clone(),
            ..known.unwrap_or_else(|| TileInput::arrow(&self.job.namespace, &self.name))
        }
    }
}
