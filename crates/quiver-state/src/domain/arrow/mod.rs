mod active_run;
mod arrow_entry;
mod arrow_origin;
mod arrow_surface;
mod auto_made;
mod download_state;
mod inference_confidence;
mod last_return;
mod outcome;
mod runtime_update;
mod step_download;
mod step_progress;
mod step_status;
mod surface_mode;

pub use active_run::ActiveRun;
pub use arrow_entry::ArrowEntry;
pub use arrow_origin::ArrowOrigin;
pub use arrow_surface::ArrowSurface;
pub use auto_made::AutoMade;
pub use download_state::DownloadState;
pub use inference_confidence::InferenceConfidence;
pub use last_return::LastReturn;
pub use outcome::Outcome;
pub use runtime_update::RuntimeUpdate;
pub use step_download::StepDownload;
pub use step_progress::StepProgress;
pub use step_status::StepStatus;
pub use surface_mode::SurfaceMode;

pub fn parse_arrow_origin(value: Option<&str>) -> ArrowOrigin {
    if value == Some("inferred") {
        ArrowOrigin::Inferred
    } else {
        ArrowOrigin::Declared
    }
}

pub fn parse_inference_confidence(value: Option<&str>) -> Option<InferenceConfidence> {
    match value? {
        "high" => Some(InferenceConfidence::High),
        "medium" => Some(InferenceConfidence::Medium),
        "low" => Some(InferenceConfidence::Low),
        _ => None,
    }
}

pub fn is_inferred(origin: Option<ArrowOrigin>) -> bool {
    origin == Some(ArrowOrigin::Inferred)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn with_a_token() -> BTreeMap<String, String> {
        BTreeMap::from([("TOKEN".to_owned(), "hunter2".to_owned())])
    }

    #[test]
    fn a_run_names_its_variables_and_does_not_tell_their_values() {
        let run = ActiveRun {
            method: "execute".into(),
            variables: with_a_token(),
            ..ActiveRun::default()
        };
        assert_eq!(
            format!("{run:?}"),
            r#"ActiveRun { method: "execute", pid: None, variables: ["TOKEN"], steps: [], surface: None }"#
        );
        let last = LastReturn {
            method: "execute".into(),
            variables: with_a_token(),
            ..LastReturn::default()
        };
        assert_eq!(
            format!("{last:?}"),
            r#"LastReturn { execution_id: None, job_id: None, method: "execute", outcome: Unknown, variables: ["TOKEN"], steps: [] }"#
        );
    }

    #[test]
    fn a_step_does_not_tell_what_its_program_printed() {
        let step = StepProgress {
            index: 0,
            title: "Unpack".into(),
            status: StepStatus::Failed,
            step_type: "run".into(),
            error: None,
            note: None,
            output: Some("hunter2".into()),
            download: None,
        };
        assert_eq!(
            format!("{step:?}"),
            r#"StepProgress { index: 0, title: "Unpack", status: Failed, step_type: "run", error: None, note: None, has_output: true, download: None }"#
        );
    }

    #[test]
    fn origin_reads_unknown_as_declared() {
        for (wire, expected) in [
            (Some("inferred"), ArrowOrigin::Inferred),
            (Some("declared"), ArrowOrigin::Declared),
            (None, ArrowOrigin::Declared),
            (Some(""), ArrowOrigin::Declared),
            (Some("something-newer"), ArrowOrigin::Declared),
        ] {
            assert_eq!(parse_arrow_origin(wire), expected);
        }
    }

    #[test]
    fn confidence_drops_unknown() {
        assert_eq!(
            parse_inference_confidence(Some("high")),
            Some(InferenceConfidence::High)
        );
        assert_eq!(
            parse_inference_confidence(Some("medium")),
            Some(InferenceConfidence::Medium)
        );
        assert_eq!(
            parse_inference_confidence(Some("low")),
            Some(InferenceConfidence::Low)
        );
        for wire in [None, Some(""), Some("certain")] {
            assert_eq!(parse_inference_confidence(wire), None);
        }
    }

    #[test]
    fn inferred_only_when_explicit() {
        assert!(is_inferred(Some(ArrowOrigin::Inferred)));
        assert!(!is_inferred(Some(ArrowOrigin::Declared)));
        assert!(!is_inferred(None));
    }
}
