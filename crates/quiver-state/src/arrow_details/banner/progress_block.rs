use crate::downloads::JobButton;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgressBlock {
    pub verb: String,
    pub kept_end: Option<String>,
    pub line: String,
    pub details: String,
    pub share: Option<f32>,
    pub job_id: Option<String>,
    pub buttons: Vec<JobButton>,
}
