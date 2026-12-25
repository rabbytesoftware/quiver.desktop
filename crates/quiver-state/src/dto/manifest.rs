use indexmap::IndexMap;
use serde::Deserialize;

use crate::domain::{
    ArrowChannel, ArrowCredit, ArrowDependency, ArrowLifecycle, ArrowMethod, ArrowPort,
    ArrowRequirement, ArrowState, ArrowStepDefinition, ArrowTarget, ArrowVariable, DependencyType,
    Exposes,
};

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelListDto {
    #[serde(default)]
    pub channels: Vec<ArrowChannel>,
}

pub fn to_arrow_channels(dto: ChannelListDto) -> Vec<ArrowChannel> {
    dto.channels
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ArrowMediaDto {
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub banner: Option<String>,
}

pub type StepDto = ArrowStepDefinition;

#[derive(Debug, Clone, Deserialize)]
pub struct MethodDto {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub available_in: Vec<ArrowState>,
    #[serde(default)]
    pub steps: Vec<StepDto>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TargetManifestDto {
    pub requirements: ArrowRequirement,
    pub lifecycle: ArrowLifecycle,
    #[serde(default)]
    pub methods: Option<IndexMap<String, MethodDto>>,
    #[serde(default)]
    pub expose: Option<Exposes>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ManifestMetadataDto {
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub maintainers: Option<Vec<ArrowCredit>>,
    #[serde(default)]
    pub credits: Option<Vec<ArrowCredit>>,
    #[serde(default)]
    pub media: Option<ArrowMediaDto>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ManifestContentDto {
    #[serde(default)]
    pub metadata: Option<ManifestMetadataDto>,
    #[serde(default)]
    pub variables: Option<Vec<ArrowVariable>>,
    #[serde(default)]
    pub netbridge: Option<Vec<ArrowPort>>,
    #[serde(default)]
    pub readme: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowManifestDto {
    pub namespace: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub variables: Option<Vec<ArrowVariable>>,
    #[serde(default)]
    pub targets: Option<IndexMap<String, TargetManifestDto>>,
    #[serde(default)]
    pub manifest: Option<ManifestContentDto>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowReadmeDto {
    pub readme: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowDependencyDto {
    pub namespace: String,
    #[serde(rename = "type")]
    pub dep_type: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowDependenciesDto {
    #[serde(default)]
    pub dependencies: Option<Vec<ArrowDependencyDto>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ArrowDependentsDto {
    #[serde(default)]
    pub dependents: Option<Vec<String>>,
}

pub fn to_arrow_dependencies(dtos: Vec<ArrowDependencyDto>) -> Vec<ArrowDependency> {
    dtos.into_iter()
        .map(|d| ArrowDependency {
            dep_type: if d.dep_type == "service" {
                DependencyType::Service
            } else {
                DependencyType::Tool
            },
            namespace: d.namespace,
        })
        .collect()
}

pub(super) fn to_targets(dto: IndexMap<String, TargetManifestDto>) -> Vec<ArrowTarget> {
    dto.into_iter()
        .map(|(platform, target)| ArrowTarget {
            platform,
            requirement: target.requirements,
            lifecycle: target.lifecycle,
            exposes: target.expose.unwrap_or_default(),
            methods: target
                .methods
                .unwrap_or_default()
                .into_iter()
                .map(|(key, m)| ArrowMethod {
                    name: if m.name.is_empty() { key } else { m.name },
                    description: m.description,
                    available_in: m.available_in,
                    steps: m.steps,
                })
                .collect(),
        })
        .collect()
}
