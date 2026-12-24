use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::arrow_state::ArrowState;
use super::extension::{AcceptedType, Extends};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepProgress {
    pub index: u32,
    pub title: String,
    pub status: StepStatus,
    #[serde(rename = "type")]
    pub step_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

impl fmt::Debug for StepProgress {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            index,
            title,
            status,
            step_type,
            error,
            note,
            output,
        } = self;
        f.debug_struct("StepProgress")
            .field("index", index)
            .field("title", title)
            .field("status", status)
            .field("step_type", step_type)
            .field("error", error)
            .field("note", note)
            .field("has_output", &output.is_some())
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SurfaceMode {
    Listen,
    Static,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrowSurface {
    pub mode: SurfaceMode,
    pub path: String,
    pub ready: bool,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveRun {
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub steps: Vec<StepProgress>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<ArrowSurface>,
}

impl fmt::Debug for ActiveRun {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            method,
            pid,
            variables,
            steps,
            surface,
        } = self;
        f.debug_struct("ActiveRun")
            .field("method", method)
            .field("pid", pid)
            .field("variables", &variables.keys())
            .field("steps", steps)
            .field("surface", surface)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Success,
    Failed,
    Cancelled,
    #[default]
    Unknown,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastReturn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    pub method: String,
    pub outcome: Outcome,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub steps: Vec<StepProgress>,
}

impl fmt::Debug for LastReturn {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let Self {
            execution_id,
            job_id,
            method,
            outcome,
            variables,
            steps,
        } = self;
        f.debug_struct("LastReturn")
            .field("execution_id", execution_id)
            .field("job_id", job_id)
            .field("method", method)
            .field("outcome", outcome)
            .field("variables", &variables.keys())
            .field("steps", steps)
            .finish()
    }
}

/// Where an arrow's manifest came from. `Declared`: the repository ships an `ARROW.md` /
/// `arrow.yaml`. `Inferred`: quiver.core's Fletcher built one from the repository's release downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArrowOrigin {
    Declared,
    Inferred,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InferenceConfidence {
    High,
    Medium,
    Low,
}

/// An older daemon that sends none, or a newer one that sends a value this build does not know,
/// reads as a declared arrow rather than a broken one.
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

/// Only an explicit `Inferred` counts: anything else, including absent, is a declared manifest.
pub fn is_inferred(origin: Option<ArrowOrigin>) -> bool {
    origin == Some(ArrowOrigin::Inferred)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArrowEntry {
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub version: String,
    pub state: ArrowState,
    #[serde(default)]
    pub awaits_state: bool,
    pub active_run: Option<ActiveRun>,
    pub last_return: Option<LastReturn>,
    pub side_run: Option<ActiveRun>,
    pub last_side_return: Option<LastReturn>,
    pub last_used_at: Option<String>,
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub host_confidence: Option<InferenceConfidence>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub parent: Option<String>,
    pub compatible_os: Vec<String>,
    pub stars: Option<u64>,
    #[serde(default)]
    pub startable: Option<bool>,
}

impl ArrowEntry {
    pub fn can_start(&self) -> bool {
        self.startable.unwrap_or(true)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuntimeUpdate {
    pub namespace: String,
    pub state: ArrowState,
    pub active_run: Option<ActiveRun>,
    pub last_return: Option<LastReturn>,
    pub side_run: Option<ActiveRun>,
    pub last_side_return: Option<LastReturn>,
}

#[cfg(test)]
mod tests {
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
        };
        assert_eq!(
            format!("{step:?}"),
            r#"StepProgress { index: 0, title: "Unpack", status: Failed, step_type: "run", error: None, note: None, has_output: true }"#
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
