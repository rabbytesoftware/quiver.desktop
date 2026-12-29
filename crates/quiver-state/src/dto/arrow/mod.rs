mod arrow_detail_dto;
mod arrow_list_response_item_dto;
mod inference_dto;
mod installed_version_dto;

use super::extension::{to_accepted_types, to_extends};
use super::manifest::{to_arrow_dependencies, to_targets, ArrowDependencyDto, ArrowManifestDto};
use super::methods::to_offered_methods;
pub use super::platform_inference::PlatformInferenceDto;
use super::runtime::to_active_run;
use super::usage::to_usage;
use crate::domain::{
    parse_arrow_origin, parse_inference_confidence, parse_selector_kind, ArrowChannel, ArrowDetail,
    ArrowMedia, AvailableVersion, PlatformInference, RuntimeUpdate,
};
use crate::namespace::selector_of;
use crate::persistence::ArrowCatalogRecord;

pub use arrow_detail_dto::ArrowDetailDto;
pub use arrow_list_response_item_dto::ArrowListResponseItemDto;
pub use inference_dto::InferenceDto;
pub use installed_version_dto::InstalledVersionDto;

fn to_media_url(url: Option<String>) -> Option<String> {
    url.filter(|url| !url.is_empty())
}

fn to_arrow_catalog_record(
    arrow: &ArrowListResponseItemDto,
    version: &InstalledVersionDto,
    connection_id: &str,
) -> ArrowCatalogRecord {
    let media = arrow.media.clone().unwrap_or_default();
    ArrowCatalogRecord {
        connection_id: connection_id.to_string(),
        namespace: format!("{}@{}", arrow.namespace, version.reference),
        name: arrow.name.clone(),
        description: arrow.description.clone(),
        tags: arrow.tags.clone().unwrap_or_default(),
        icon: to_media_url(media.icon),
        banner: to_media_url(media.banner),
        version: version.resolved_ref.clone().unwrap_or_default(),
        last_used_at: version.last_used_at.clone(),
        origin: Some(parse_arrow_origin(arrow.origin.as_deref())),
        confidence: parse_inference_confidence(arrow.confidence.as_deref()),
        host_confidence: parse_inference_confidence(arrow.host_confidence.as_deref()),
        extends: arrow.extends.clone().map(to_extends),
        accepts: to_accepted_types(arrow.accepts.clone()),
        parent: arrow.parent.clone(),
        compatible_os: arrow.compatible_os.clone().unwrap_or_default(),
        stars: arrow.stars,
        startable: version.startable.or(arrow.startable),
    }
}

fn to_arrow_versions<'a>(
    arrow: &'a ArrowListResponseItemDto,
    connection_id: &'a str,
) -> impl Iterator<Item = ArrowCatalogRecord> + 'a {
    arrow
        .versions
        .iter()
        .map(move |version| to_arrow_catalog_record(arrow, version, connection_id))
}

pub fn to_arrow_catalog_records(
    items: &[ArrowListResponseItemDto],
    connection_id: &str,
) -> Vec<ArrowCatalogRecord> {
    items
        .iter()
        .flat_map(|arrow| to_arrow_versions(arrow, connection_id))
        .collect()
}

fn to_initial_versions(
    arrow: &ArrowListResponseItemDto
) -> impl Iterator<Item = RuntimeUpdate> + '_ {
    arrow.versions.iter().map(|version| RuntimeUpdate {
        namespace: format!("{}@{}", arrow.namespace, version.reference),
        state: version.state,
        ..RuntimeUpdate::default()
    })
}

pub fn to_initial_runtime_updates(items: &[ArrowListResponseItemDto]) -> Vec<RuntimeUpdate> {
    items.iter().flat_map(to_initial_versions).collect()
}

fn to_platform_inference(dto: PlatformInferenceDto) -> PlatformInference {
    PlatformInference {
        confidence: parse_inference_confidence(Some(&dto.confidence)),
        warnings: dto.warnings.unwrap_or_default(),
    }
}

fn to_available(dto: Option<AvailableVersion>) -> Option<AvailableVersion> {
    dto.filter(|a| !a.reference.is_empty())
}

pub fn to_arrow_detail(
    detail: ArrowDetailDto,
    manifest: ArrowManifestDto,
    channels: Vec<ArrowChannel>,
    readme: Option<String>,
    dependencies: Vec<ArrowDependencyDto>,
    dependents: Vec<String>,
) -> ArrowDetail {
    let content = manifest.manifest.unwrap_or_default();
    let meta = content.metadata.unwrap_or_default();
    let media = meta.media.unwrap_or_default();
    let available = to_available(detail.available);
    let inference = detail.inference.unwrap_or_default();
    ArrowDetail {
        selector: selector_of(&detail.namespace).to_string(),
        license: detail.license.or(meta.license).unwrap_or_default(),
        url: meta.url.unwrap_or_default(),
        tags: detail.tags.unwrap_or_default(),
        media: ArrowMedia {
            icon: media.icon,
            banner: media.banner,
        },
        maintainers: meta.maintainers.unwrap_or_default(),
        credits: meta.credits.unwrap_or_default(),
        netbridge: content.netbridge.unwrap_or_default(),
        variables: manifest.variables.unwrap_or_default(),
        targets: to_targets(manifest.targets.unwrap_or_default()),
        state: detail.state,
        awaits_state: false,
        user_installed: detail.user_installed,
        installed_at: detail.installed_at,
        selector_kind: parse_selector_kind(detail.selector_kind.as_deref()),
        resolved_ref: detail.resolved_ref.unwrap_or_default(),
        installed_commit: detail.installed_commit.unwrap_or_default(),
        outdated: detail.outdated.unwrap_or(available.is_some()),
        available,
        active_run: to_active_run(detail.active_run),
        last_return: detail.last_return,
        origin: Some(parse_arrow_origin(detail.origin.as_deref())),
        confidence: parse_inference_confidence(inference.confidence.as_deref()),
        warnings: inference.warnings.unwrap_or_default(),
        platform_inferences: inference
            .platforms
            .unwrap_or_default()
            .into_iter()
            .map(|(platform, read)| (platform, to_platform_inference(read)))
            .collect(),
        general_warnings: inference.general_warnings.unwrap_or_default(),
        methods: detail.methods.map(to_offered_methods),
        last_used_at: detail.last_used_at,
        beside_run: None,
        last_beside_return: None,
        extends: detail.extends.map(to_extends),
        accepts: to_accepted_types(detail.accepts),
        parent: detail.parent,
        stars: detail.stars,
        usage: detail.usage.map(to_usage),
        startable: None,
        channels,
        readme,
        dependencies: to_arrow_dependencies(dependencies),
        dependents,
        namespace: detail.namespace,
        name: detail.name,
        description: detail.description,
    }
}
