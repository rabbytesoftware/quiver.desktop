use super::action::EXECUTE;
use crate::arrow_details::steps::steps_of;
use crate::domain::ArrowDetail;

pub fn has_execute(
    detail: &ArrowDetail,
    platform: &str,
) -> bool {
    let Some(methods) = &detail.methods else {
        return !steps_of(detail, platform, EXECUTE).is_empty();
    };
    methods.iter().any(|method| method.name == EXECUTE)
}
