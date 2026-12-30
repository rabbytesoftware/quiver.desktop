mod arrow_dependencies_dto;
mod arrow_dependency_dto;
mod arrow_dependents_dto;
mod arrow_manifest_dto;
mod arrow_media_dto;
mod arrow_readme_dto;
mod channel_list_dto;
mod manifest_content_dto;
mod manifest_metadata_dto;
mod method_dto;
mod target_manifest_dto;

use indexmap::IndexMap;

use crate::domain::{
    ArrowChannel, ArrowDependency, ArrowMethod, ArrowStepDefinition, ArrowTarget, DependencyType,
};

pub use arrow_dependencies_dto::ArrowDependenciesDto;
pub use arrow_dependency_dto::ArrowDependencyDto;
pub use arrow_dependents_dto::ArrowDependentsDto;
pub use arrow_manifest_dto::ArrowManifestDto;
pub use arrow_media_dto::ArrowMediaDto;
pub use arrow_readme_dto::ArrowReadmeDto;
pub use channel_list_dto::ChannelListDto;
pub use manifest_content_dto::ManifestContentDto;
pub use manifest_metadata_dto::ManifestMetadataDto;
pub use method_dto::MethodDto;
pub use target_manifest_dto::TargetManifestDto;

pub type StepDto = ArrowStepDefinition;

pub fn to_arrow_channels(dto: ChannelListDto) -> Vec<ArrowChannel> {
    dto.channels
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
