use serde::Deserialize;

use super::InferenceDto;
use crate::domain::{ArrowState, AvailableVersion, LastReturn};
use crate::dto::extension::{AcceptedTypeDto, ExtendsDto};
use crate::dto::methods::MethodDto;
use crate::dto::runtime::ActiveRunDto;
use crate::dto::usage::UsageDto;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ArrowDetailDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub license: Option<String>,
    pub state: ArrowState,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub installed_at: Option<String>,
    #[serde(default)]
    pub last_used_at: Option<String>,
    #[serde(default)]
    pub user_installed: bool,
    #[serde(default)]
    pub selector_kind: Option<String>,
    #[serde(default)]
    pub resolved_ref: Option<String>,
    #[serde(default)]
    pub installed_commit: Option<String>,
    #[serde(default)]
    pub available: Option<AvailableVersion>,
    #[serde(default)]
    pub outdated: Option<bool>,
    #[serde(default)]
    pub active_run: Option<ActiveRunDto>,
    #[serde(default)]
    pub last_return: Option<LastReturn>,
    #[serde(default)]
    pub origin: Option<String>,
    #[serde(default)]
    pub inference: Option<InferenceDto>,
    #[serde(flatten)]
    pub extends: Option<ExtendsDto>,
    #[serde(default)]
    pub accepts: Option<Vec<AcceptedTypeDto>>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub stars: Option<u64>,
    #[serde(default)]
    pub methods: Option<Vec<MethodDto>>,
    #[serde(default)]
    pub usage: Option<UsageDto>,
}
