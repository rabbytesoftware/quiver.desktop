use crate::domain::{ArrowEntry, DownloadJob};
use crate::namespace::{bare_namespace, name_in};
use crate::tile::TileInput;

pub(super) fn entry_of(
    job: &DownloadJob,
    row: impl Fn(&str) -> Option<ArrowEntry>,
) -> Option<ArrowEntry> {
    row(&job.namespace)
        .or_else(|| job.switch_to.as_deref().and_then(&row))
        .or_else(|| row(bare_namespace(&job.namespace)))
}

pub(super) fn tile_of(
    job: &DownloadJob,
    row: Option<&ArrowEntry>,
) -> TileInput {
    let unknown = || TileInput {
        opens: job.namespace.clone(),
        ..TileInput::arrow(&job.namespace, name_in(&job.namespace))
    };
    TileInput {
        version: job.target_ref.clone(),
        ..row.map_or_else(unknown, TileInput::from_arrow_entry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "github.com/a/game@stable";

    #[test]
    fn a_card_shows_the_version_on_its_way_and_opens_the_one_its_job_names() {
        let job = DownloadJob {
            namespace: GAME.into(),
            target_ref: "v2".into(),
            ..DownloadJob::default()
        };
        let row = ArrowEntry {
            namespace: GAME.into(),
            name: "Game".into(),
            icon: Some("game.png".into()),
            version: "v1".into(),
            ..ArrowEntry::default()
        };
        let known = TileInput {
            version: "v2".into(),
            ..TileInput::from_arrow_entry(&row)
        };
        let unknown = TileInput {
            opens: GAME.into(),
            version: "v2".into(),
            ..TileInput::arrow(GAME, "game")
        };
        assert_eq!(tile_of(&job, Some(&row)), known);
        assert_eq!(tile_of(&job, None), unknown);
    }
}
