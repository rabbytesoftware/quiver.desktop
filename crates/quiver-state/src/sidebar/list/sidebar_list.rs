use super::{ArrowRow, RowJob, SidebarRow};
use crate::domain::DownloadJob;
use crate::downloads::HostDownloads;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SidebarList {
    pub rows: Vec<SidebarRow>,
    pub is_unreachable: bool,
    pub is_unread: bool,
}

impl SidebarList {
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && !self.is_unread && !self.is_unreachable
    }

    pub fn follow_jobs(
        &mut self,
        downloads: &HostDownloads,
    ) {
        let active: Vec<&DownloadJob> = downloads.active_jobs().collect();
        for row in &mut self.rows {
            follow_in(arrows_of(row), &active, downloads);
        }
    }
}

fn arrows_of(row: &mut SidebarRow) -> &mut [ArrowRow] {
    match row {
        SidebarRow::Folder(folder) => &mut folder.arrows,
        SidebarRow::Arrow(arrow) => std::slice::from_mut(arrow),
    }
}

fn follow_in(
    rows: &mut [ArrowRow],
    active: &[&DownloadJob],
    downloads: &HostDownloads,
) {
    for row in rows {
        row.job = job_of(row, active, downloads);
        follow_in(&mut row.extensions, active, downloads);
    }
}

fn job_of(
    row: &ArrowRow,
    active: &[&DownloadJob],
    downloads: &HostDownloads,
) -> Option<RowJob> {
    let namespace = &row.entry.namespace;
    let job = active.iter().find(|job| job.concerns(namespace))?;
    Some(RowJob::of(job, downloads))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{DownloadProgress, DownloadQueue, DownloadStage, DownloadVerb};
    use crate::downloads::{CardJob, CardStage, DownloadFacts};
    use crate::library::fixtures::entry;
    use crate::sidebar::FolderRow;

    const APP: &str = "github.com/acme/app@stable";
    const THEME: &str = "github.com/acme/dark@stable";
    const GAME: &str = "github.com/acme/game@stable";
    const RECEIVED: u64 = 5;
    const TOTAL: u64 = 100;

    fn row(
        namespace: &str,
        job: Option<RowJob>,
        extensions: Vec<ArrowRow>,
    ) -> ArrowRow {
        ArrowRow {
            entry: entry(namespace, "Name"),
            folder: None,
            app: None,
            type_label: None,
            extensions,
            is_folded: false,
            has_state: true,
            job,
        }
    }

    fn list([app, theme, game]: [Option<RowJob>; 3]) -> SidebarList {
        let folder = FolderRow {
            id: "f".into(),
            name: "F".into(),
            is_open: true,
            arrows: vec![row(APP, app, vec![row(THEME, theme, Vec::new())])],
        };
        let game = SidebarRow::Arrow(Box::new(row(GAME, game, Vec::new())));
        SidebarList {
            rows: vec![SidebarRow::Folder(folder), game],
            ..SidebarList::default()
        }
    }

    fn job(
        namespace: &str,
        stage: DownloadStage,
    ) -> DownloadJob {
        DownloadJob {
            id: namespace.into(),
            namespace: namespace.into(),
            stage,
            position: Some(u32::from(namespace != THEME)),
            ..DownloadJob::default()
        }
    }

    fn downloads(paused: bool) -> HostDownloads {
        HostDownloads {
            queue: DownloadQueue {
                jobs: vec![
                    job(APP, DownloadStage::Done),
                    job(THEME, DownloadStage::Downloading),
                    job(GAME, DownloadStage::Queued),
                ],
                paused,
                ..DownloadQueue::default()
            },
            progress: Some(DownloadProgress {
                job_id: THEME.into(),
                received: RECEIVED,
                total: Some(TOTAL),
                ..DownloadProgress::default()
            }),
            ..HostDownloads::default()
        }
    }

    fn known(
        stage: CardStage,
        facts: DownloadFacts,
    ) -> Option<RowJob> {
        let card = CardJob {
            stage,
            verb: DownloadVerb::Install,
            waits_for: None,
        };
        Some(RowJob { card, facts })
    }

    #[test]
    fn each_row_knows_its_own_job_and_forgets_it_when_it_ends() {
        let mut found = list([None, None, None]);
        found.follow_jobs(&downloads(false));
        let received = DownloadFacts {
            received: RECEIVED,
            total: Some(TOTAL),
            rate: Some(0),
            eta_seconds: None,
        };
        let waits = known(CardStage::Waiting, DownloadFacts::default());
        let loads = known(CardStage::Downloading, received);
        assert_eq!(found, list([None, loads, waits.clone()]));
        found.follow_jobs(&downloads(true));
        let rests = known(CardStage::Paused, DownloadFacts::default());
        assert_eq!(found, list([None, rests, waits]));
        found.follow_jobs(&HostDownloads::default());
        assert_eq!(found, list([None, None, None]));
    }
}
