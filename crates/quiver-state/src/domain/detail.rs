use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::arrow::{ActiveRun, ArrowOrigin, InferenceConfidence, LastReturn};
use super::arrow_state::ArrowState;
use super::extension::{AcceptedType, Extends};
use super::method::OfferedMethod;
use super::platform_inference::PlatformInference;
use super::step::ArrowTarget;
use super::usage::Usage;

/// A named credit -- quiver.core's `domain.Credit`: maintainers and credits are both arrays of this, never plain strings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrowCredit {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArrowMedia {
    pub icon: Option<String>,
    pub banner: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VariableType {
    Number,
    Boolean,
    Select,
    /// Also what the daemon's empty `type` means: a manifest that declares no type is a text field.
    #[serde(other)]
    String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArrowVariable {
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub var_type: VariableType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensitive: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortProtocol {
    Tcp,
    Udp,
}

impl PortProtocol {
    pub fn name(self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Udp => "UDP",
        }
    }
}

/// quiver.core's `netbridge.PortDef` -- name/protocol/default/required only. No live "currently bound" flag exists in core; don't invent one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrowPort {
    pub name: String,
    pub protocol: PortProtocol,
    pub default: u32,
    pub required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DependencyType {
    Tool,
    Service,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelKind {
    Ordered,
    Pointer,
}

/// One published release channel. `Ordered` carries ranked tags (`members`, highest-precedence
/// first, `members[0]` equal to `latest`); `Pointer` is an unversioned branch/ref with nothing to
/// rank, so `count`/`members` are absent and `latest` is its only version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrowChannel {
    pub name: String,
    pub kind: ChannelKind,
    pub latest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SelectorKind {
    #[default]
    Pin,
    Channel,
    Constraint,
    Commit,
}

/// An older core sends no kind at all, which quiver.core itself reads as a pin of the identity's ref.
pub fn parse_selector_kind(value: Option<&str>) -> SelectorKind {
    match value {
        Some("channel") => SelectorKind::Channel,
        Some("constraint") => SelectorKind::Constraint,
        Some("commit") => SelectorKind::Commit,
        _ => SelectorKind::Pin,
    }
}

/// A newer ref an installed row's selector points at, and the commit it resolves to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvailableVersion {
    #[serde(rename = "ref", default)]
    pub reference: String,
    #[serde(default)]
    pub commit: String,
}

/// One resolved entry from `GET /v0/arrow/:ns/dependencies` -- namespace and ref already resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrowDependency {
    pub namespace: String,
    pub dep_type: DependencyType,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArrowDetail {
    pub origin: Option<ArrowOrigin>,
    pub confidence: Option<InferenceConfidence>,
    pub warnings: Vec<String>,
    pub platform_inferences: BTreeMap<String, PlatformInference>,
    pub general_warnings: Vec<String>,
    pub namespace: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub url: String,
    pub tags: Vec<String>,
    pub media: ArrowMedia,
    pub maintainers: Vec<ArrowCredit>,
    pub credits: Vec<ArrowCredit>,
    pub netbridge: Vec<ArrowPort>,
    pub variables: Vec<ArrowVariable>,
    pub targets: Vec<ArrowTarget>,
    pub methods: Option<Vec<OfferedMethod>>,
    pub state: ArrowState,
    pub awaits_state: bool,
    pub user_installed: bool,
    pub installed_at: Option<String>,
    pub last_used_at: Option<String>,
    pub selector: String,
    pub selector_kind: SelectorKind,
    pub resolved_ref: String,
    pub installed_commit: String,
    pub available: Option<AvailableVersion>,
    pub outdated: bool,
    pub active_run: Option<ActiveRun>,
    pub last_return: Option<LastReturn>,
    pub side_run: Option<ActiveRun>,
    pub last_side_return: Option<LastReturn>,
    pub channels: Vec<ArrowChannel>,
    pub readme: Option<String>,
    pub dependencies: Vec<ArrowDependency>,
    pub dependents: Vec<String>,
    pub extends: Option<Extends>,
    pub accepts: Vec<AcceptedType>,
    pub parent: Option<String>,
    pub stars: Option<u64>,
    pub usage: Option<Usage>,
    pub startable: Option<bool>,
}

impl ArrowDetail {
    pub fn has_update(&self) -> bool {
        self.state == ArrowState::Outdated || self.available.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::VariableType;

    #[test]
    fn an_undeclared_type_reads_as_a_text_variable() {
        let read = |t: &str| serde_json::from_str::<VariableType>(&format!("\"{t}\"")).unwrap();
        assert_eq!(read(""), VariableType::String);
        assert_eq!(read("string"), VariableType::String);
        assert_eq!(read("number"), VariableType::Number);
        assert_eq!(read("select"), VariableType::Select);
    }
}
