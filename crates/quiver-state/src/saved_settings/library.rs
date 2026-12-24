use std::collections::{BTreeMap, BTreeSet};

use super::{SavedHost, SavedSettings, SecretName};
use crate::domain::{DownloadJob, DownloadStage};
use crate::namespace::bare_namespace;

fn is_moving(
    job: &DownloadJob,
    arrow: &str,
) -> bool {
    let has_ended = matches!(
        job.stage,
        DownloadStage::Done | DownloadStage::Failed | DownloadStage::Cancelled
    );
    job.switch_to.is_some() && job.namespace == arrow && !has_ended
}

fn missing_by_bare_name(
    known: &BTreeSet<String>,
    library: &BTreeSet<String>,
) -> BTreeMap<String, Vec<String>> {
    let mut missing: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for arrow in known.difference(library) {
        let bare = bare_namespace(arrow).to_string();
        missing.entry(bare).or_default().push(arrow.clone());
    }
    missing
}

fn new_under<'a>(
    bare: &str,
    known: &'a BTreeSet<String>,
    library: &'a BTreeSet<String>,
) -> Vec<&'a String> {
    library
        .difference(known)
        .filter(|arrow| bare_namespace(arrow) == bare)
        .collect()
}

impl SavedSettings {
    fn holds(
        &self,
        saved: &SavedHost,
        host: &str,
        arrow: &str,
    ) -> bool {
        let in_file = saved.arrows.get(arrow).is_some_and(|kept| !kept.is_empty());
        let belongs = |name: &SecretName| name.belongs_to(host, arrow);
        in_file || self.for_next_run.read(|kept| kept.keys().any(belongs))
    }

    fn forget_every_version(
        &self,
        host: &str,
        bare: &str,
    ) -> crate::Result<()> {
        let is_version = |arrow: &str| bare_namespace(arrow) == bare;
        self.change_host(host, |saved| {
            let (gone, kept) = std::mem::take(&mut saved.arrows)
                .into_iter()
                .partition(|(arrow, _)| is_version(arrow));
            saved.arrows = kept;
            let gone: BTreeMap<_, _> = gone;
            for arrow in gone.into_values() {
                saved.discard(host, arrow);
            }
        })?;
        self.drop_for_next_run(|name| name.host == host && is_version(&name.arrow));
        Ok(())
    }

    fn follow_missing(
        &self,
        host: &str,
        bare: &str,
        missing: Vec<String>,
        library: &BTreeSet<String>,
    ) -> crate::Result<Vec<String>> {
        if !library.iter().any(|arrow| bare_namespace(arrow) == bare) {
            self.forget_every_version(host, bare)?;
            return Ok(Vec::new());
        }
        let saved = self.read_host(host)?;
        let new = new_under(bare, &saved.library, library);
        if let ([from], [to]) = (missing.as_slice(), new.as_slice()) {
            if !self.holds(&saved, host, to) {
                self.move_to(host, from, to)?;
                return Ok(Vec::new());
            }
        }
        Ok(missing
            .into_iter()
            .filter(|arrow| self.holds(&saved, host, arrow))
            .collect())
    }

    pub fn keep_library(
        &self,
        host: &str,
        library: &BTreeSet<String>,
        jobs: &[DownloadJob],
    ) -> crate::Result<()> {
        let known = self.read_host(host)?.library;
        let mut kept = library.clone();
        for (bare, missing) in missing_by_bare_name(&known, library) {
            let is_on_its_way = |arrow: &String| jobs.iter().any(|job| is_moving(job, arrow));
            if missing.iter().any(is_on_its_way) {
                kept.extend(missing);
                continue;
            }
            kept.extend(self.follow_missing(host, &bare, missing, library)?);
        }
        self.change_host(host, |saved| saved.library = kept)
    }
}
