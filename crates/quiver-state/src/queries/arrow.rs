use std::collections::BTreeMap;

use futures_util::future::join_all;

use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::{ArrowChannel, ArrowDependency, ArrowDetail, LastReturn};
use crate::dto::arrow::{to_arrow_detail, ArrowDetailDto};
use crate::dto::manifest::{
    to_arrow_channels, to_arrow_dependencies, ArrowDependenciesDto, ArrowDependentsDto,
    ArrowManifestDto, ArrowReadmeDto, ChannelListDto,
};
use crate::namespace::{bare_namespace, namespace_segment};
use crate::Result;

fn or_on_not_found<T>(
    result: Result<T>,
    fallback: T,
) -> Result<T> {
    match result {
        Err(err) if err.is_not_found() => Ok(fallback),
        other => other,
    }
}

pub async fn fetch_readme(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<Option<String>> {
    let dto = api
        .get::<ArrowReadmeDto>(&format!(
            "/v0/arrow/{}/readme",
            namespace_segment(namespace)
        ))
        .await;
    or_on_not_found(dto.map(|d| Some(d.readme)), None)
}

pub async fn fetch_channels(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<Vec<ArrowChannel>> {
    let path = format!(
        "/v0/arrow/{}/channels",
        namespace_segment(bare_namespace(namespace))
    );
    let dto = api
        .get::<ChannelListDto>(&path)
        .await
        .map(to_arrow_channels);
    or_on_not_found(dto, vec![])
}

pub async fn fetch_dependencies(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<Vec<ArrowDependency>> {
    let path = format!("/v0/arrow/{}/dependencies", namespace_segment(namespace));
    let dto = api
        .get::<ArrowDependenciesDto>(&path)
        .await
        .map(|d| to_arrow_dependencies(d.dependencies.unwrap_or_default()));
    or_on_not_found(dto, vec![])
}

pub async fn fetch_dependents(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<Vec<String>> {
    let path = format!("/v0/arrow/{}/dependents", namespace_segment(namespace));
    let dto = api
        .get::<ArrowDependentsDto>(&path)
        .await
        .map(|d| d.dependents.unwrap_or_default());
    or_on_not_found(dto, vec![])
}

pub async fn fetch_dependents_of(
    api: &dyn CoreApi,
    arrows: Vec<String>,
) -> BTreeMap<String, Vec<String>> {
    let reads = arrows
        .into_iter()
        .map(|arrow| readable_dependents(api, arrow));
    join_all(reads).await.into_iter().flatten().collect()
}

async fn readable_dependents(
    api: &dyn CoreApi,
    arrow: String,
) -> Option<(String, Vec<String>)> {
    match fetch_dependents(api, &arrow).await {
        Ok(dependents) => Some((arrow, dependents)),
        Err(err) => {
            let reason = err.without_what_core_said();
            log::warn!("{arrow}: what needs it could not be read: {reason}");
            None
        }
    }
}

pub async fn fetch_last_return(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<Option<LastReturn>> {
    let path = format!("/v0/arrow/{}", namespace_segment(namespace));
    let detail = api.get::<ArrowDetailDto>(&path).await?;
    Ok(detail.last_return)
}

pub async fn fetch_can_start(
    api: &dyn CoreApi,
    namespace: &str,
    platform: &str,
) -> Result<bool> {
    let path = format!("/v0/arrow/{}/manifest", namespace_segment(namespace));
    let manifest = api.get::<ArrowManifestDto>(&path).await?;
    let targets = manifest.targets.unwrap_or_default();
    let target = targets.get(platform);
    Ok(target.is_some_and(|target| !target.lifecycle.execute.is_empty()))
}

pub async fn fetch_arrow_detail(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<ArrowDetail> {
    let base = format!("/v0/arrow/{}", namespace_segment(namespace));
    let manifest_path = format!("{base}/manifest");
    let (detail, manifest) = tokio::join!(
        api.get::<ArrowDetailDto>(&base),
        api.get::<ArrowManifestDto>(&manifest_path)
    );
    Ok(to_arrow_detail(
        detail?,
        manifest?,
        vec![],
        None,
        vec![],
        vec![],
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::{ChannelKind, DependencyType};

    const NS: &str = "github.com/rabbyte/minecraft@v1.21.4";
    const SEG: &str = "github.com%2Frabbyte%2Fminecraft%40v1.21.4";

    fn api() -> FakeCoreApi {
        FakeCoreApi::new()
    }

    fn routes_for_detail(api: &FakeCoreApi) {
        api.route(
            Method::Get,
            &format!("/v0/arrow/{SEG}"),
            json!({"namespace": NS, "name": "M", "description": "d", "state": "ready", "tags": null, "user_installed": true}),
        );
        api.route(
            Method::Get,
            &format!("/v0/arrow/{SEG}/manifest"),
            json!({"namespace": "github.com/rabbyte/minecraft", "name": "M", "tags": null, "variables": null, "targets": {}, "manifest": null}),
        );
    }

    #[tokio::test]
    async fn detail_fetches_only_detail_and_manifest_with_placeholders_for_the_slow_fields() {
        let api = api();
        routes_for_detail(&api);
        let d = fetch_arrow_detail(&api, NS).await.unwrap();
        assert_eq!(
            api.calls().len(),
            2,
            "never readme/channels/dependencies/dependents"
        );
        assert!(
            d.channels.is_empty()
                && d.readme.is_none()
                && d.dependencies.is_empty()
                && d.dependents.is_empty()
        );
    }

    #[tokio::test]
    async fn detail_fails_when_the_manifest_fails() {
        let api = api();
        routes_for_detail(&api);
        api.route_error(
            Method::Get,
            &format!("/v0/arrow/{SEG}/manifest"),
            500,
            "boom",
        );
        assert!(fetch_arrow_detail(&api, NS).await.is_err());
    }

    #[tokio::test]
    async fn channels_read_the_bare_namespace_and_map() {
        let api = api();
        api.route(
            Method::Get,
            "/v0/arrow/github.com%2Frabbyte%2Fminecraft/channels",
            json!({"channels": [{"name": "stable", "kind": "ordered", "latest": "v2", "count": 1, "members": ["v2"]}]}),
        );
        let channels = fetch_channels(&api, NS).await.unwrap();
        assert_eq!(
            (channels[0].kind, channels[0].latest.as_str()),
            (ChannelKind::Ordered, "v2")
        );
    }

    #[tokio::test]
    async fn readme_reads_the_identity_and_returns_the_prose() {
        let api = api();
        api.route(
            Method::Get,
            &format!("/v0/arrow/{SEG}/readme"),
            json!({"namespace": NS, "readme": "# Hi"}),
        );
        assert_eq!(
            fetch_readme(&api, NS).await.unwrap().as_deref(),
            Some("# Hi")
        );
    }

    #[tokio::test]
    async fn dependencies_read_the_full_namespace_and_map() {
        let api = api();
        api.route(
            Method::Get,
            &format!("/v0/arrow/{SEG}/dependencies"),
            json!({"namespace": NS, "dependencies": [{"namespace": "java@21", "type": "tool"}]}),
        );
        let deps = fetch_dependencies(&api, NS).await.unwrap();
        assert_eq!(
            (deps[0].namespace.as_str(), deps[0].dep_type),
            ("java@21", DependencyType::Tool)
        );
    }

    #[tokio::test]
    async fn dependents_read_the_full_namespace() {
        let api = api();
        api.route(
            Method::Get,
            &format!("/v0/arrow/{SEG}/dependents"),
            json!({"namespace": NS, "dependents": ["a@1"]}),
        );
        assert_eq!(fetch_dependents(&api, NS).await.unwrap(), vec!["a@1"]);
    }

    #[tokio::test]
    async fn each_optional_read_falls_back_on_a_404_and_errors_on_anything_else() {
        let api = api();
        assert_eq!(fetch_readme(&api, NS).await.unwrap(), None);
        assert!(fetch_channels(&api, NS).await.unwrap().is_empty());
        assert!(fetch_dependencies(&api, NS).await.unwrap().is_empty());
        assert!(fetch_dependents(&api, NS).await.unwrap().is_empty());

        let broken = FakeCoreApi::new();
        for suffix in ["readme", "dependencies", "dependents"] {
            broken.route_error(
                Method::Get,
                &format!("/v0/arrow/{SEG}/{suffix}"),
                500,
                "boom",
            );
        }
        broken.route_error(
            Method::Get,
            "/v0/arrow/github.com%2Frabbyte%2Fminecraft/channels",
            500,
            "boom",
        );
        assert!(fetch_readme(&broken, NS).await.is_err());
        assert!(fetch_channels(&broken, NS).await.is_err());
        assert!(fetch_dependencies(&broken, NS).await.is_err());
        assert!(fetch_dependents(&broken, NS).await.is_err());
    }

    #[tokio::test]
    async fn every_real_arrow_loads_through_every_read_the_page_makes() {
        fn fixture(file: &str) -> Option<serde_json::Value> {
            let path = format!("{}/tests/fixtures/real/{file}", env!("CARGO_MANIFEST_DIR"));
            let wrapped: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            (wrapped["ok"] == true).then(|| wrapped["data"].clone())
        }
        for (name, owner) in [
            ("crowbar", "char2cs"),
            ("quiver.chat", "rabbytesoftware"),
            ("quiver.core", "rabbytesoftware"),
            ("quiver.desktop", "rabbytesoftware"),
        ] {
            let namespace = format!("github.com/{owner}/{name}");
            let seg = namespace_segment(&namespace);
            let api = api();
            for (read, suffix) in [
                ("detail", ""),
                ("manifest", "/manifest"),
                ("readme", "/readme"),
                ("channels", "/channels"),
                ("dependencies", "/dependencies"),
                ("dependents", "/dependents"),
            ] {
                let path = format!("/v0/arrow/{seg}{suffix}");
                match fixture(&format!("{name}.{read}.json")) {
                    Some(data) => api.route(Method::Get, &path, data),
                    None => api.route_error(Method::Get, &path, 404, "not found"),
                }
            }
            let detail = fetch_arrow_detail(&api, &namespace)
                .await
                .unwrap_or_else(|e| panic!("{namespace}: {e:?}"));
            assert!(!detail.targets.is_empty(), "{namespace} has no targets");
            for target in &detail.targets {
                assert!(
                    target.methods.iter().all(|m| !m.name.is_empty()),
                    "{namespace} {}: an unnamed method",
                    target.platform
                );
            }
            fetch_readme(&api, &namespace)
                .await
                .unwrap_or_else(|e| panic!("{namespace} readme: {e:?}"));
            fetch_channels(&api, &namespace)
                .await
                .unwrap_or_else(|e| panic!("{namespace} channels: {e:?}"));
            fetch_dependencies(&api, &namespace)
                .await
                .unwrap_or_else(|e| panic!("{namespace} dependencies: {e:?}"));
            fetch_dependents(&api, &namespace)
                .await
                .unwrap_or_else(|e| panic!("{namespace} dependents: {e:?}"));
        }
    }

    #[test]
    fn the_real_library_and_search_answers_decode() {
        let read = |file: &str| -> serde_json::Value {
            let path = format!("{}/tests/fixtures/real/{file}", env!("CARGO_MANIFEST_DIR"));
            serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(path).unwrap())
                .unwrap()["data"]
                .clone()
        };
        let library: Vec<crate::dto::arrow::ArrowListResponseItemDto> =
            serde_json::from_value(read("library.json")).unwrap();
        assert!(!library.is_empty());
        let search: Vec<crate::dto::search::SearchResultDto> =
            serde_json::from_value(read("search.json")).unwrap();
        assert!(search.iter().any(|r| r.namespace.contains("quiver")));
    }
}
