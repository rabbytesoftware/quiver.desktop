mod about_line;
mod available_version;
mod failed_update;
mod installed_row;
mod newest_job;
mod nothing_new;
mod quiver_part;
mod quiver_updates;
mod release;
#[cfg(test)]
mod tests;
mod update_card;
mod update_facts;
mod update_rows;
mod update_step;

use self::update_facts::UpdateFacts;
use crate::arrow_details::invoke::ActionFailure;
use crate::arrow_details::run_failure::reason_of;
use crate::domain::ArrowState;

pub use about_line::AboutLine;
pub use available_version::AvailableVersion;
pub use failed_update::FailedUpdate;
pub use installed_row::InstalledRow;
pub use newest_job::NewestJob;
pub use nothing_new::NothingNew;
pub use quiver_part::QuiverPart;
pub use quiver_updates::QuiverUpdates;
pub use release::Release;
pub use update_card::UpdateCard;
pub use update_rows::UpdateRows;
pub use update_step::UpdateStep;

const TOO_MANY_REQUESTS: u16 = 429;
const SERVER_ERRORS: u16 = 500;

fn update_rows(facts: &UpdateFacts<'_>) -> UpdateRows {
    let is_updating = facts.state == ArrowState::Updating || facts.is_update_sent;
    let failed = what_failed(facts);
    UpdateRows {
        installed: Some(facts.installed.name.clone()).filter(|name| !name.is_empty()),
        available: available_version(facts),
        problem: problem(facts, failed.map(|(_, error)| error), is_updating),
        retry: failed
            .filter(|(_, error)| is_retryable(error))
            .map(|(step, _)| step),
        can_check: !(is_updating || facts.is_check_sent),
        can_update: !is_updating,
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

fn what_failed<'a>(facts: &UpdateFacts<'a>) -> Option<(UpdateStep, &'a ActionFailure)> {
    if facts.is_update_sent {
        return None;
    }
    let update = facts.update_error.map(|error| (UpdateStep::Update, error));
    let check = facts.check_error.map(|error| (UpdateStep::Check, error));
    update.or(check)
}

fn is_retryable(failure: &ActionFailure) -> bool {
    failure
        .status
        .is_none_or(|status| status == TOO_MANY_REQUESTS || status >= SERVER_ERRORS)
}

fn problem(
    facts: &UpdateFacts<'_>,
    failure: Option<&ActionFailure>,
    is_updating: bool,
) -> Option<String> {
    if let Some(failure) = failure {
        return Some(failure.message.clone());
    }
    if is_updating {
        return None;
    }
    if *facts.newest_job == NewestJob::NoneOfTheRow {
        return facts.failed_run.and_then(reason_of);
    }
    let (failed, row) = (facts.newest_job.failed_update()?, facts.row?);
    let is_over = failed.is_over(facts.installed, row, facts.available);
    (!is_over).then(|| failed.reason.clone())
}
