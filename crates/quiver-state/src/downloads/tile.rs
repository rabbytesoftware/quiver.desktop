use super::{OutsideArrow, OutsideArrows};
use crate::domain::{ArrowEntry, DownloadJob};
use crate::namespace::{address_of, bare_namespace, name_in};
use crate::tile::{Marks, TileInput};

pub(super) fn entry_of(
    job: &DownloadJob,
    row: impl Fn(&str) -> Option<ArrowEntry>,
) -> Option<ArrowEntry> {
    row(&job.namespace).or_else(|| job.switch_to.as_deref().and_then(&row))
}

pub(super) fn tile_of(
    job: &DownloadJob,
    entry: Option<&ArrowEntry>,
    outside: &OutsideArrows,
    row: impl Fn(&str) -> Option<ArrowEntry>,
) -> TileInput {
    let version = job.target_ref.clone();
    if let Some(entry) = entry {
        return TileInput {
            version,
            ..TileInput::from_arrow_entry(entry)
        };
    }
    let unknown = TileInput {
        version,
        opens: job.namespace.clone(),
        ..TileInput::arrow(&job.namespace, name_in(&job.namespace))
    };
    let Some(another_version) = row(bare_namespace(&job.namespace)) else {
        return match outside.get(&job.namespace) {
            Some(arrow) => of_outside(arrow, unknown),
            None => unknown,
        };
    };
    TileInput {
        marks: Marks::from(&another_version),
        name: another_version.name,
        description: another_version.description,
        icon: another_version.icon,
        banner: another_version.banner,
        ..unknown
    }
}

fn of_outside(
    arrow: &OutsideArrow,
    unknown: TileInput,
) -> TileInput {
    TileInput {
        name: arrow.name.clone(),
        description: arrow.description.clone(),
        icon: arrow.icon.clone(),
        banner: arrow.banner.clone(),
        marks: arrow.marks.clone(),
        ..unknown
    }
}

pub(super) fn address_shown(
    job: &DownloadJob,
    entry: Option<&ArrowEntry>,
    outside: &OutsideArrows,
) -> String {
    if let Some(entry) = entry {
        return address_of(&entry.namespace, &entry.version);
    }
    let read = outside.get(&job.namespace);
    let resolved = read.filter(|arrow| arrow.namespace == job.namespace);
    let resolved = resolved.map(|arrow| arrow.version.as_str());
    address_of(&job.namespace, resolved.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::page::Hero;
    use crate::domain::{ArrowDetail, ArrowMedia, ArrowOrigin};
    use crate::downloads::OutsideRead;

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
        let outside = OutsideArrows::default();
        assert_eq!(tile_of(&job, Some(&row), &outside, |_| None), known);
        assert_eq!(tile_of(&job, None, &outside, |_| None), unknown);
    }

    fn zen() -> ArrowDetail {
        ArrowDetail {
            namespace: "github.com/zen-browser/desktop@b".into(),
            name: "Zen Browser".into(),
            description: "A calmer browser".into(),
            resolved_ref: "1.28b".into(),
            origin: Some(ArrowOrigin::Inferred),
            media: ArrowMedia {
                icon: Some("zen.png".into()),
                banner: Some("zen-wide.png".into()),
            },
            ..ArrowDetail::default()
        }
    }

    #[test]
    fn an_arrow_that_left_the_library_keeps_its_name_and_its_pictures_once_it_is_read() {
        let detail = zen();
        let job = DownloadJob {
            namespace: detail.namespace.clone(),
            target_ref: "1.28b".into(),
            ..DownloadJob::default()
        };
        let mut outside = OutsideArrows::default();
        let unknown = TileInput {
            opens: job.namespace.clone(),
            version: "1.28b".into(),
            ..TileInput::arrow(&job.namespace, "desktop")
        };
        for read in [OutsideRead::UnderWay, OutsideRead::Unanswered] {
            outside.note(&job.namespace, read);
            assert_eq!(tile_of(&job, None, &outside, |_| None), unknown);
            assert_eq!(address_shown(&job, None, &outside), job.namespace);
        }
        let arrow = OutsideArrow::of(&detail, None);
        outside.note(&job.namespace, OutsideRead::Answered(Box::new(arrow)));
        let shown = TileInput {
            name: "Zen Browser".into(),
            description: "A calmer browser".into(),
            icon: Some("zen.png".into()),
            banner: Some("zen-wide.png".into()),
            marks: Marks::of_detail(&detail, None),
            ..unknown
        };
        assert_eq!(tile_of(&job, None, &outside, |_| None), shown);
    }

    #[test]
    fn the_address_is_the_one_of_the_arrow_s_page() {
        let detail = zen();
        let job = DownloadJob {
            namespace: detail.namespace.clone(),
            target_ref: "1.29b".into(),
            ..DownloadJob::default()
        };
        let row = ArrowEntry {
            namespace: detail.namespace.clone(),
            version: detail.resolved_ref.clone(),
            ..ArrowEntry::default()
        };
        let mut outside = OutsideArrows::default();
        let arrow = OutsideArrow::of(&detail, None);
        outside.note(&job.namespace, OutsideRead::Answered(Box::new(arrow)));
        let addresses = [Some(&row), None].map(|row| address_shown(&job, row, &outside));
        let of_another_version = DownloadJob {
            namespace: "github.com/zen-browser/desktop@twilight".into(),
            ..DownloadJob::default()
        };
        assert_eq!(
            address_shown(&of_another_version, None, &outside),
            of_another_version.namespace
        );
        let page = Hero::of(&detail).address;
        assert_eq!(addresses, [page.clone(), page]);
    }
}
