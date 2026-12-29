use std::fmt;

use serde::{Deserialize, Serialize};

use super::{StepDownload, StepStatus};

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<StepDownload>,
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
            download,
        } = self;
        f.debug_struct("StepProgress")
            .field("index", index)
            .field("title", title)
            .field("status", status)
            .field("step_type", step_type)
            .field("error", error)
            .field("note", note)
            .field("has_output", &output.is_some())
            .field("download", download)
            .finish()
    }
}
