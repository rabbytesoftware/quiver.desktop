mod about_line;
mod available_version;
mod failed_update;
mod newest_job;
mod nothing_new;
mod quiver_part;
mod quiver_updates;
mod release;
mod row_reads;
#[cfg(test)]
mod tests;
mod update_card;
mod update_facts;
mod update_rows;
mod update_step;

use self::update_facts::UpdateFacts;
use crate::arrow_details::run_failure::reason_of;
use crate::domain::ArrowState;

pub use about_line::AboutLine;
pub use available_version::AvailableVersion;
pub use failed_update::FailedUpdate;
pub use newest_job::NewestJob;
pub use nothing_new::NothingNew;
pub use quiver_part::QuiverPart;
pub use quiver_updates::QuiverUpdates;
pub use release::Release;
pub use row_reads::{ReadRow, RowReads};
pub use update_card::UpdateCard;
pub use update_rows::UpdateRows;
pub use update_step::UpdateStep;

fn update_rows(facts: &UpdateFacts<'_>) -> UpdateRows {
    let is_updating = facts.state == ArrowState::Updating || facts.is_update_sent;
    let problem = failed_before(facts).filter(|_| !is_updating);
    let is_unsure = problem.is_some() || facts.has_check_failed;
    UpdateRows {
        installed: Some(facts.installed.name.clone()).filter(|name| !name.is_empty()),
        available: match available_version(facts) {
            AvailableVersion::UpToDate if is_unsure => AvailableVersion::Unknown,
            available => available,
        },
        problem,
        can_check: !(is_updating || facts.is_check_sent),
        can_update: !is_updating,
    }
}

fn failed_before(facts: &UpdateFacts<'_>) -> Option<String> {
    let reads = facts.reads;
    match facts.newest_job {
        NewestJob::NoneOfTheRow => facts.failed_run.and_then(reason_of),
        NewestJob::NothingToTell => None,
        NewestJob::UpdateFailed(failed) => {
            let is_answered = reads.row().is_some() || reads.has_failed();
            let is_told = is_answered && !reads.was_updated_since(failed);
            is_told.then(|| failed.reason.clone())
        }
    }
}

fn available_version(facts: &UpdateFacts<'_>) -> AvailableVersion {
    let is_ahead = |available: &&Release| !available.is_same_as(facts.installed);
    match facts.available.filter(is_ahead) {
        Some(release) => AvailableVersion::Ahead(release.name.clone()),
        None if facts.is_checked => AvailableVersion::UpToDate,
        None => AvailableVersion::Unknown,
    }
}
