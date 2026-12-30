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

use crate::arrow_details::steps::ports_of;
use crate::domain::{ArrowDetail, ConsentPermission, INTERNET};

pub fn asked_by(
    detail: &ArrowDetail,
    platform: &str,
    method: &str,
) -> Option<ConsentPermission> {
    let ports = ports_of(detail, platform, method);
    (!ports.is_empty()).then(|| ConsentPermission {
        kind: INTERNET.into(),
        arrow: detail.namespace.clone(),
        ports,
    })
}

#[cfg(test)]
mod tests;
