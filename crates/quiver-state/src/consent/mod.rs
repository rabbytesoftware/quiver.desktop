mod consent_arrow;
mod consent_group;
mod consent_port;
mod consent_question;
mod covered;

pub use consent_arrow::ConsentArrow;
pub use consent_group::ConsentGroup;
pub use consent_port::ConsentPort;
pub use consent_question::ConsentQuestion;
pub use covered::uncovered;

use crate::domain::{ArrowDetail, ConsentPermission};

pub fn asked_by(
    detail: &ArrowDetail,
    method: &str,
) -> Vec<ConsentPermission> {
    detail
        .methods
        .iter()
        .flatten()
        .filter(|offered| offered.name == method && offered.consent.required)
        .flat_map(|offered| offered.consent.permissions.clone())
        .collect()
}

#[cfg(test)]
mod tests;
