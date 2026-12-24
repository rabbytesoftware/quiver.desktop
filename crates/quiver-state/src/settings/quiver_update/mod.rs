mod quiver_part;
#[cfg(test)]
mod tests;
mod update_card;
mod update_facts;
mod update_note;
mod update_rows;
mod update_step;

use self::update_facts::UpdateFacts;
use crate::arrow_details::invoke::ActionFailure;
use crate::arrow_details::run_failure::reason_of;
use crate::domain::ArrowState;

pub use quiver_part::QuiverPart;
pub use update_card::UpdateCard;
pub use update_note::UpdateNote;
pub use update_rows::UpdateRows;
pub use update_step::UpdateStep;

const TOO_MANY_REQUESTS: u16 = 429;
const SERVER_ERRORS: u16 = 500;

fn update_rows(facts: &UpdateFacts<'_>) -> UpdateRows {
    let available = facts
        .available
        .filter(|available| !is_same_release(available, facts.installed));
    let is_updating = facts.state == ArrowState::Updating || facts.is_update_sent;
    let failed = what_failed(facts);
    UpdateRows {
        installed: (!facts.installed.is_empty()).then(|| facts.installed.to_owned()),
        available: available.map(str::to_owned),
        note: note(facts, failed.map(|(_, error)| error), is_updating),
        retry: failed
            .filter(|(_, error)| is_retryable(error))
            .map(|(step, _)| step),
        can_check: !(is_updating || facts.is_check_sent),
        can_update: !is_updating,
    }
}

fn is_same_release(
    available: &str,
    installed: &str,
) -> bool {
    !installed.is_empty()
        && (available == installed || number_of(available) == number_of(installed))
}

fn number_of(release: &str) -> &str {
    let release = release.trim();
    let release = release.rsplit_once('@').map_or(release, |(_, name)| name);
    release.trim_start_matches(|letter: char| !letter.is_ascii_digit())
}

fn what_failed<'a>(facts: &UpdateFacts<'a>) -> Option<(UpdateStep, &'a ActionFailure)> {
    let update = facts.update_error.map(|error| (UpdateStep::Update, error));
    let check = facts.check_error.map(|error| (UpdateStep::Check, error));
    update.or(check)
}

fn is_retryable(failure: &ActionFailure) -> bool {
    failure
        .status
        .is_none_or(|status| status == TOO_MANY_REQUESTS || status >= SERVER_ERRORS)
}

fn note(
    facts: &UpdateFacts<'_>,
    failure: Option<&ActionFailure>,
    is_updating: bool,
) -> UpdateNote {
    if let Some(failure) = failure {
        return UpdateNote::Failure(failure.message.clone());
    }
    if is_updating {
        return UpdateNote::None;
    }
    if let Some(run) = facts.failed_run {
        return UpdateNote::FailedRun(reason_of(run));
    }
    match facts.is_checked && facts.available.is_none() {
        true => UpdateNote::UpToDate,
        false => UpdateNote::None,
    }
}
