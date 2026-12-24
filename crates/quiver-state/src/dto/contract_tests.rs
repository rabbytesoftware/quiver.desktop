use std::collections::BTreeMap;

use serde_json::json;

use super::arrow::*;
use super::manifest::ArrowManifestDto;
use super::runtime::{to_runtime_update, RuntimeUpdateDto};
use super::search::{to_search_entry, SearchResultDto};
use crate::domain::*;
use crate::persistence::ArrowCatalogRecord;

macro_rules! example {
    ($file:literal) => {
        serde_json::from_str(include_str!(concat!(
            "../../tests/fixtures/contract/",
            $file
        )))
        .unwrap()
    };
}

const CROWBAR: &str = "github.com/char2cs/crowbar";

fn extends_crowbar() -> Option<Extends> {
    Some(Extends {
        namespace: CROWBAR.into(),
        extension_type: "extension".into(),
    })
}

fn accepted_types() -> Vec<AcceptedType> {
    [
        ("extension", "Extension", "Extensions"),
        ("theme", "Theme", "Themes"),
    ]
    .map(|(key, label, plural)| AcceptedType {
        key: key.into(),
        label: label.into(),
        plural: plural.into(),
    })
    .to_vec()
}

fn detail(dto: ArrowDetailDto) -> ArrowDetail {
    let manifest: ArrowManifestDto =
        serde_json::from_value(json!({"namespace": "", "name": ""})).unwrap();
    to_arrow_detail(dto, manifest, vec![], None, vec![], vec![])
}

#[test]
fn a_library_row_keeps_everything_the_list_says() {
    let library: Vec<ArrowListResponseItemDto> = example!("arrow_list.json");
    let records = to_arrow_catalog_records(&library, "local");
    assert_eq!(
        records[1],
        ArrowCatalogRecord {
            connection_id: "local".into(),
            namespace: "github.com/acme/crowbar-jira@stable".into(),
            name: "Jira".into(),
            description: "Jira issues beside every chat".into(),
            tags: vec!["quiver-ext-crowbar".into()],
            version: "v0.3.0".into(),
            origin: Some(ArrowOrigin::Declared),
            extends: extends_crowbar(),
            parent: Some("github.com/char2cs/crowbar@stable".into()),
            compatible_os: vec!["darwin/arm64".into(), "linux/amd64".into()],
            ..ArrowCatalogRecord::default()
        }
    );
    assert_eq!(records[0].accepts, accepted_types());
    assert_eq!(
        (
            records[2].confidence,
            records[2].host_confidence,
            records[2].stars
        ),
        (
            Some(InferenceConfidence::Medium),
            Some(InferenceConfidence::High),
            Some(0)
        )
    );
}

#[test]
fn an_arrow_keeps_its_methods_size_and_platform_warnings() {
    let game = detail(example!("arrow_detail.json"));
    let methods = game.methods.unwrap();
    assert_eq!(
        methods[2],
        OfferedMethod {
            name: "backup".into(),
            kind: MethodKind::Custom,
            available_in: vec![ArrowState::Running],
            consent: Consent::default(),
        }
    );
    assert_eq!(
        game.usage,
        Some(Usage {
            bytes: 412_345_678,
            files: 1204,
            measured_at: "2026-12-23T14:05:00Z".into(),
        })
    );
    assert_eq!(
        game.platform_inferences,
        BTreeMap::from([
            (
                "darwin/arm64".to_string(),
                PlatformInference {
                    confidence: Some(InferenceConfidence::High),
                    warnings: vec![],
                }
            ),
            (
                "windows/arm64".to_string(),
                PlatformInference {
                    confidence: Some(InferenceConfidence::Medium),
                    warnings: vec!["emulated".into()],
                }
            ),
        ])
    );
    assert_eq!(game.last_used_at.as_deref(), Some("2026-12-22T21:15:00Z"));
}

#[test]
fn a_host_that_sends_no_methods_is_told_apart_from_an_arrow_without_any() {
    let parent = detail(example!("arrow_detail_parent.json"));
    assert_eq!(
        (parent.methods, parent.accepts),
        (Some(vec![]), accepted_types())
    );
    let extension: ArrowDetailDto = example!("arrow_detail_extension.json");
    let older = detail(ArrowDetailDto {
        methods: None,
        ..extension
    });
    assert_eq!((older.methods, older.extends), (None, extends_crowbar()));
}

#[test]
fn a_run_beside_the_arrow_reaches_the_domain_with_its_steps() {
    let running: RuntimeUpdateDto = example!("runtime_side_run.json");
    let running = to_runtime_update(running);
    assert_eq!(running.side_run.unwrap().steps[0].title, "Saving the world");
    let ended: RuntimeUpdateDto = example!("runtime_last_side_return.json");
    assert_eq!(
        to_runtime_update(ended).last_side_return,
        Some(LastReturn {
            execution_id: Some("b7206fd4-1c8e-4a35-93d9-e8f5a04c7b12".into()),
            method: "backup".into(),
            outcome: Outcome::Success,
            variables: BTreeMap::new(),
            steps: vec![StepProgress {
                index: 0,
                title: "Saving the world".into(),
                status: StepStatus::Completed,
                step_type: "run".into(),
                error: None,
                note: None,
                output: None,
            }],
        })
    );
}

#[test]
fn a_search_result_without_stars_does_not_claim_zero() {
    let found: Vec<SearchResultDto> = example!("search_results.json");
    let entries: Vec<SearchEntry> = found.into_iter().map(to_search_entry).collect();
    assert_eq!(
        entries.iter().map(|e| e.stars).collect::<Vec<_>>()[..],
        [Some(1240), Some(57), None]
    );
    assert_eq!(entries[1].extends, extends_crowbar());
    assert_eq!(entries[2].host_confidence, Some(InferenceConfidence::High));
}
