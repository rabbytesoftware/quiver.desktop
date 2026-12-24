//! Notes for an arrow whose manifest Fletcher inferred from release downloads.

use crate::domain::{is_inferred, ArrowDetail, InferenceConfidence};
use crate::i18n::{en::arrow, Key};

/// The message for a generator warning code; `None` for a code this build does not know.
pub fn warning_key(code: &str) -> Option<Key> {
    Some(match code {
        "assumed_arch" => arrow::INFERRED_WARNING_ASSUMED_ARCH,
        "emulated" => arrow::INFERRED_WARNING_EMULATED,
        "windows_exe_unverified" => arrow::INFERRED_WARNING_WINDOWS_EXE_UNVERIFIED,
        "name_mismatch" => arrow::INFERRED_WARNING_NAME_MISMATCH,
        "unpinned_rolling_tag" => arrow::INFERRED_WARNING_UNPINNED_ROLLING_TAG,
        _ => return None,
    })
}

pub fn confidence_key(confidence: &str) -> Option<Key> {
    Some(match confidence {
        "high" => arrow::INFERRED_CONFIDENCE_HIGH,
        "medium" => arrow::INFERRED_CONFIDENCE_MEDIUM,
        "low" => arrow::INFERRED_CONFIDENCE_LOW,
        _ => return None,
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildMatch {
    pub level: Option<InferenceConfidence>,
    pub warnings: Vec<Key>,
}

pub fn build_match(
    detail: &ArrowDetail,
    host_platform: Option<&str>,
) -> Option<BuildMatch> {
    if !is_inferred(detail.origin) {
        return None;
    }
    let own = host_platform.and_then(|platform| detail.platform_inferences.get(platform));
    let (level, codes) = match own {
        Some(own) => (own.confidence, [&own.warnings, &detail.general_warnings]),
        None => (
            detail.confidence,
            [&detail.warnings, &detail.general_warnings],
        ),
    };
    let mut warnings: Vec<Key> = Vec::new();
    for key in codes.into_iter().flatten().filter_map(|c| warning_key(c)) {
        if !warnings.contains(&key) {
            warnings.push(key);
        }
    }
    Some(BuildMatch { level, warnings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{ArrowOrigin, PlatformInference};

    #[test]
    fn known_codes_map_and_unknown_ones_do_not() {
        assert!(warning_key("assumed_arch").is_some());
        assert!(warning_key("toString").is_none());
        assert!(confidence_key("medium").is_some());
        assert!(confidence_key("certain").is_none());
    }

    #[test]
    fn the_hosts_own_warnings_come_first_then_the_general_ones() {
        let on = |confidence, warnings: &[&str]| PlatformInference {
            confidence: Some(confidence),
            warnings: warnings.iter().map(|code| (*code).into()).collect(),
        };
        let detail = ArrowDetail {
            origin: Some(ArrowOrigin::Inferred),
            confidence: Some(InferenceConfidence::Low),
            warnings: vec!["emulated".into(), "assumed_arch".into()],
            general_warnings: vec!["name_mismatch".into(), "emulated".into()],
            platform_inferences: [
                ("linux/amd64", on(InferenceConfidence::High, &[])),
                (
                    "windows/arm64",
                    on(InferenceConfidence::Medium, &["emulated", "from_later"]),
                ),
            ]
            .map(|(platform, inference)| (platform.to_string(), inference))
            .into(),
            ..ArrowDetail::default()
        };
        let expected = |level, warnings: &[Key]| {
            Some(BuildMatch {
                level: Some(level),
                warnings: warnings.to_vec(),
            })
        };
        let emulated = arrow::INFERRED_WARNING_EMULATED;
        let misnamed = arrow::INFERRED_WARNING_NAME_MISMATCH;
        assert_eq!(
            build_match(&detail, Some("windows/arm64")),
            expected(InferenceConfidence::Medium, &[emulated, misnamed])
        );
        assert_eq!(
            build_match(&detail, Some("linux/amd64")),
            expected(InferenceConfidence::High, &[misnamed, emulated])
        );
        let assumed = arrow::INFERRED_WARNING_ASSUMED_ARCH;
        assert_eq!(
            build_match(&detail, None),
            expected(InferenceConfidence::Low, &[emulated, assumed, misnamed])
        );
        assert_eq!(build_match(&ArrowDetail::default(), None), None);
    }
}
