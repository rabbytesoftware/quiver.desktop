use std::sync::Arc;

use serde_json::{json, Value};

use crate::core_api::{CoreApi, Method};
use crate::namespace::namespace_segment;
use crate::Result;

const FRONT: u32 = 0;

#[derive(Clone)]
pub struct DownloadMutations {
    api: Arc<dyn CoreApi>,
}

impl DownloadMutations {
    pub fn new(api: Arc<dyn CoreApi>) -> Self {
        Self { api }
    }

    async fn send(
        &self,
        method: Method,
        row: &str,
        body: Option<Value>,
    ) -> Result<()> {
        let path = format!("/v0/runtime/{}/download", namespace_segment(row));
        self.api.request(method, &path, body).await?;
        Ok(())
    }

    pub async fn pause(
        &self,
        row: &str,
    ) -> Result<()> {
        let body = json!({"paused": true});
        self.send(Method::Patch, row, Some(body)).await
    }

    pub async fn resume(
        &self,
        row: &str,
    ) -> Result<()> {
        let body = json!({"paused": false});
        self.send(Method::Patch, row, Some(body)).await
    }

    pub async fn move_to(
        &self,
        row: &str,
        place: u32,
    ) -> Result<()> {
        let body = json!({ "place": place });
        self.send(Method::Patch, row, Some(body)).await
    }

    pub async fn download_now(
        &self,
        row: &str,
    ) -> Result<()> {
        self.move_to(row, FRONT).await
    }

    pub async fn cancel(
        &self,
        row: &str,
    ) -> Result<()> {
        self.send(Method::Delete, row, None).await
    }
}
