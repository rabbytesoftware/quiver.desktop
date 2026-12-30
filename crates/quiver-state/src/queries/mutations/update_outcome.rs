#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateOutcome {
    Started,
    Current,
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;
    use serde_json::Value;

    use super::super::super::client::QueryClient;
    use super::super::super::keys::collection_key;
    use super::super::{Mutations, Variables};
    use super::*;
    use crate::core_api::FakeCoreApi;
    use crate::core_api::{ApiResult, Method};
    use crate::domain::CollectionDetail;
    use crate::domain::{CollectionListItem, CollectionMedia};
    use crate::namespace::namespace_segment;

    fn setup() -> (FakeCoreApi, QueryClient, Mutations) {
        let api = FakeCoreApi::new();
        let queries = QueryClient::new();
        let m = Mutations::new(Arc::new(api.clone()), queries.clone());
        (api, queries, m)
    }

    fn vars(pairs: &[(&str, &str)]) -> Variables {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[tokio::test]
    async fn lifecycle_verbs_post_to_the_runtime_path_with_a_variables_body() {
        let (api, _q, m) = setup();
        let ns = "github.com/rabbyte/minecraft@v1.21.4";
        let seg = "github.com%2Frabbyte%2Fminecraft%40v1.21.4";
        for verb in ["install", "stop", "execute", "backup"] {
            api.route_status(
                Method::Post,
                &format!("/v0/runtime/{seg}/{verb}"),
                202,
                None,
            );
        }
        m.install(ns, &vars(&[("K", "v")])).await.unwrap();
        m.stop(ns, &Variables::new()).await.unwrap();
        m.execute_arrow(ns, &Variables::new()).await.unwrap();
        m.execute(ns, "backup", &Variables::new()).await.unwrap();
        let calls = api.calls();
        assert_eq!(calls[0].path, format!("/v0/runtime/{seg}/install"));
        assert_eq!(calls[0].body, Some(json!({"variables": {"K": "v"}})));
        assert_eq!(
            calls[1].body,
            Some(json!({"variables": {}})),
            "variables default to an empty object"
        );
        assert_eq!(calls[2].path, format!("/v0/runtime/{seg}/execute"));
        assert_eq!(calls[3].path, format!("/v0/runtime/{seg}/backup"));
        assert!(calls.iter().all(|c| c.method == Method::Post));
    }

    #[tokio::test]
    async fn update_tells_a_started_202_from_a_nothing_newer_200() {
        let (api, _q, m) = setup();
        api.route_status(Method::Post, "/v0/runtime/a/update", 202, None);
        assert_eq!(
            m.update("a", &Variables::new()).await.unwrap(),
            UpdateOutcome::Started
        );
        api.route_status(Method::Post, "/v0/runtime/a/update", 200, None);
        assert_eq!(
            m.update("a", &Variables::new()).await.unwrap(),
            UpdateOutcome::Current
        );
    }

    #[tokio::test]
    async fn register_remove_and_recheck_address_the_identity_as_one_path_segment() {
        let (api, _q, m) = setup();
        for ns in [
            "github.com/x/y@beta",
            "github.com/x/y@feat/x",
            "github.com/x/y@v1.*",
        ] {
            api.route_status(
                Method::Post,
                &format!("/v0/arrow/{}", namespace_segment(ns)),
                200,
                None,
            );
            m.register_arrow(ns).await.unwrap();
        }
        let paths: Vec<_> = api.calls().into_iter().map(|c| c.path).collect();
        assert_eq!(
            paths,
            vec![
                "/v0/arrow/github.com%2Fx%2Fy%40beta",
                "/v0/arrow/github.com%2Fx%2Fy%40feat%2Fx",
                "/v0/arrow/github.com%2Fx%2Fy%40v1.*"
            ]
        );
        assert!(
            api.calls().iter().all(|c| c.body.is_none()),
            "the selector lives in the path"
        );

        api.route_status(
            Method::Delete,
            "/v0/arrow/github.com%2Fx%2Fy%40v1",
            204,
            None,
        );
        m.remove_arrow("github.com/x/y@v1").await.unwrap();
        api.route(
            Method::Patch,
            "/v0/arrow/n",
            json!({"available": {"ref": "v2", "commit": "c"}}),
        );
        assert_eq!(
            m.recheck_arrow("n")
                .await
                .unwrap()
                .available
                .unwrap()
                .reference,
            "v2"
        );
        api.route_status(Method::Patch, "/v0/arrow/n", 200, None);
        assert!(m.recheck_arrow("n").await.unwrap().available.is_none());
    }

    fn detail(followed: bool) -> CollectionDetail {
        CollectionDetail {
            item: CollectionListItem {
                namespace: "github.com/r/col".into(),
                name: "Col".into(),
                description: String::new(),
                tags: vec![],
                followed,
                arrow_count: 0,
                media: CollectionMedia::default(),
            },
            url: None,
            maintainers: vec![],
            media: CollectionMedia::default(),
            arrows: vec![],
        }
    }

    const FOLLOW: &str = "/v0/collection/github.com%2Fr%2Fcol/follow";
    const NS: &str = "github.com/r/col";

    #[tokio::test]
    async fn follow_flips_the_cache_optimistically_and_invalidates_once_settled() {
        let (api, q, m) = setup();
        api.route_status(Method::Post, FOLLOW, 204, None);
        q.set_data(&collection_key(NS), &detail(false));
        m.follow_collection(NS).await.unwrap();
        assert!(
            q.get_data::<CollectionDetail>(&collection_key(NS))
                .unwrap()
                .item
                .followed
        );
        assert_eq!(
            q.epoch(&collection_key(NS)),
            1,
            "neither endpoint returns a body to reconcile against"
        );
    }

    #[tokio::test]
    async fn the_optimistic_flip_is_visible_while_the_request_is_in_flight() {
        let (api, q, m) = setup();
        let observed = Arc::new(std::sync::Mutex::new(None));
        let (sink, probe) = (observed.clone(), q.clone());
        api.route_fn(Method::Post, FOLLOW, move |_| {
            *sink.lock().unwrap() = probe
                .get_data::<CollectionDetail>(&collection_key(NS))
                .map(|d| d.item.followed);
            async {
                Ok(ApiResult {
                    status: 204,
                    data: None,
                })
            }
        });
        q.set_data(&collection_key(NS), &detail(false));
        m.follow_collection(NS).await.unwrap();
        assert_eq!(*observed.lock().unwrap(), Some(true));
    }

    #[tokio::test]
    async fn unfollow_deletes_and_flips_to_false() {
        let (api, q, m) = setup();
        api.route_status(Method::Delete, FOLLOW, 204, None);
        q.set_data(&collection_key(NS), &detail(true));
        m.unfollow_collection(NS).await.unwrap();
        assert!(
            !q.get_data::<CollectionDetail>(&collection_key(NS))
                .unwrap()
                .item
                .followed
        );
    }

    #[tokio::test]
    async fn a_failed_request_rolls_the_flip_back_and_still_invalidates() {
        let (api, q, m) = setup();
        api.route_error(Method::Post, FOLLOW, 500, "boom");
        q.set_data(&collection_key(NS), &detail(false));
        assert!(m.follow_collection(NS).await.is_err());
        assert!(
            !q.get_data::<CollectionDetail>(&collection_key(NS))
                .unwrap()
                .item
                .followed
        );
        assert_eq!(q.epoch(&collection_key(NS)), 1);
    }

    #[tokio::test]
    async fn nothing_cached_means_nothing_to_flip_or_roll_back() {
        let (api, q, m) = setup();
        api.route_error(Method::Post, FOLLOW, 500, "boom");
        assert!(m.follow_collection(NS).await.is_err());
        assert_eq!(q.get_data::<Value>(&collection_key(NS)), None);
        api.route_status(Method::Post, FOLLOW, 204, None);
        m.follow_collection(NS).await.unwrap();
        assert_eq!(q.get_data::<Value>(&collection_key(NS)), None);
    }
}
