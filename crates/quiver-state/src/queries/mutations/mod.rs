mod recheck_result;
mod update_outcome;

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::json;

use super::client::QueryClient;
use super::collection::collection_path;
use super::keys::collection_key;
use crate::core_api::{ApiResult, CoreApi, CoreApiExt, Method};
use crate::domain::CollectionDetail;
use crate::namespace::namespace_segment;
use crate::Result;

pub use recheck_result::RecheckResult;
pub use update_outcome::UpdateOutcome;

pub type Variables = BTreeMap<String, String>;

#[derive(Clone)]
pub struct Mutations {
    api: Arc<dyn CoreApi>,
    queries: QueryClient,
}

impl Mutations {
    pub fn new(
        api: Arc<dyn CoreApi>,
        queries: QueryClient,
    ) -> Self {
        Self { api, queries }
    }

    async fn runtime_request(
        &self,
        namespace: &str,
        method: &str,
        variables: &Variables,
    ) -> Result<ApiResult<Option<serde_json::Value>>> {
        let path = format!("/v0/runtime/{}/{method}", namespace_segment(namespace));
        Ok(self
            .api
            .request(Method::Post, &path, Some(json!({ "variables": variables })))
            .await?)
    }

    pub async fn runtime_method(
        &self,
        namespace: &str,
        method: &str,
        variables: &Variables,
    ) -> Result<()> {
        self.runtime_request(namespace, method, variables)
            .await
            .map(drop)
    }

    pub async fn install(
        &self,
        namespace: &str,
        variables: &Variables,
    ) -> Result<()> {
        self.runtime_method(namespace, "install", variables).await
    }

    pub async fn stop(
        &self,
        namespace: &str,
        variables: &Variables,
    ) -> Result<()> {
        self.runtime_method(namespace, "stop", variables).await
    }

    pub async fn update(
        &self,
        namespace: &str,
        variables: &Variables,
    ) -> Result<UpdateOutcome> {
        let result = self.runtime_request(namespace, "update", variables).await?;
        Ok(if result.status == 202 {
            UpdateOutcome::Started
        } else {
            UpdateOutcome::Current
        })
    }

    pub async fn execute_arrow(
        &self,
        namespace: &str,
        variables: &Variables,
    ) -> Result<()> {
        self.runtime_method(namespace, "execute", variables).await
    }

    pub async fn execute(
        &self,
        namespace: &str,
        method: &str,
        variables: &Variables,
    ) -> Result<()> {
        self.runtime_method(namespace, method, variables).await
    }

    pub async fn register_arrow(
        &self,
        namespace: &str,
    ) -> Result<()> {
        let path = format!("/v0/arrow/{}", namespace_segment(namespace));
        self.api
            .send(Method::Post, &path, None)
            .await
            .map(drop)
            .map_err(Into::into)
    }

    pub async fn remove_arrow(
        &self,
        namespace: &str,
    ) -> Result<()> {
        let path = format!("/v0/arrow/{}", namespace_segment(namespace));
        self.api
            .send(Method::Delete, &path, None)
            .await
            .map(drop)
            .map_err(Into::into)
    }

    pub async fn recheck_arrow(
        &self,
        namespace: &str,
    ) -> Result<RecheckResult> {
        let path = format!("/v0/arrow/{}", namespace_segment(namespace));
        let data = self.api.send(Method::Patch, &path, None).await?;
        Ok(data
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default())
    }

    pub async fn follow_collection(
        &self,
        namespace: &str,
    ) -> Result<()> {
        self.set_collection_followed(Method::Post, true, namespace)
            .await
    }

    pub async fn unfollow_collection(
        &self,
        namespace: &str,
    ) -> Result<()> {
        self.set_collection_followed(Method::Delete, false, namespace)
            .await
    }

    async fn set_collection_followed(
        &self,
        method: Method,
        followed: bool,
        namespace: &str,
    ) -> Result<()> {
        let key = collection_key(namespace);
        let previous: Option<CollectionDetail> = self.queries.get_data(&key);
        if let Some(prev) = &previous {
            let mut flipped = prev.clone();
            flipped.item.followed = followed;
            self.queries.set_data(&key, &flipped);
        }
        let path = format!("{}/follow", collection_path(namespace));
        let result = self.api.send(method, &path, None).await;
        if result.is_err() {
            if let Some(prev) = &previous {
                self.queries.set_data(&key, prev);
            }
        }
        self.queries.invalidate(&key);
        result.map(drop).map_err(Into::into)
    }
}
