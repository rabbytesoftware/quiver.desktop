use super::action::EXECUTE;
use crate::arrow_details::steps::steps_of;
use crate::domain::ArrowDetail;

fn declares_execute(
    detail: &ArrowDetail,
    platform: &str,
) -> bool {
    let Some(methods) = &detail.methods else {
        return !steps_of(detail, platform, EXECUTE).is_empty();
    };
    methods.iter().any(|method| method.name == EXECUTE)
}

pub fn has_execute(
    detail: &ArrowDetail,
    platform: &str,
) -> bool {
    detail
        .startable
        .unwrap_or_else(|| declares_execute(detail, platform))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::OfferedMethod;

    #[test]
    fn what_core_says_of_a_start_comes_before_the_manifest() {
        let execute = OfferedMethod {
            name: EXECUTE.into(),
            ..OfferedMethod::default()
        };
        for (startable, methods, expected) in [
            (None, vec![execute.clone()], true),
            (None, vec![], false),
            (Some(false), vec![execute], false),
            (Some(true), vec![], true),
        ] {
            let detail = ArrowDetail {
                startable,
                methods: Some(methods),
                ..ArrowDetail::default()
            };
            assert_eq!(has_execute(&detail, "linux/amd64"), expected, "{detail:?}");
        }
    }
}
