use std::sync::Arc;

use quiver_core_client::NewRoute;
use serde::Serialize;

use super::host::Host;
use super::mutations::Variables;
use crate::core_api::{ApiResult, CoreApi, Method};
use crate::dto::download::DownloadMoveRequestDto;
use crate::dto::switch_request::SwitchRequestDto;
use crate::namespace::{encode_uri_component, namespace_segment, with_selector};
use crate::{Error, Result};

pub const DOWNLOADS_PATH: &str = "/v0/download";
pub const FRONT: u32 = 0;

#[derive(Clone)]
pub struct DownloadMutations {
    api: Arc<dyn CoreApi>,
    host: Host,
}

fn body<T: Serialize>(request: &T) -> Result<Option<serde_json::Value>> {
    serde_json::to_value(request)
        .map(Some)
        .map_err(|err| Error::decode("request", err))
}

impl DownloadMutations {
    pub fn new(
        api: Arc<dyn CoreApi>,
        host: Host,
    ) -> Self {
        Self { api, host }
    }

    pub fn host(&self) -> &Host {
        &self.host
    }

    async fn send(
        &self,
        route: NewRoute,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<ApiResult<Option<serde_json::Value>>> {
        let request = async { Ok(self.api.request(method, path, body).await?) };
        self.host.ask(route, request).await
    }

    async fn change_job(
        &self,
        method: Method,
        job_id: &str,
        action: &str,
        body: Option<serde_json::Value>,
    ) -> Result<()> {
        let path = format!("{DOWNLOADS_PATH}/{}{action}", encode_uri_component(job_id));
        self.send(NewRoute::Downloads, method, &path, body)
            .await
            .map(drop)
    }

    pub async fn pause(
        &self,
        job_id: &str,
    ) -> Result<()> {
        self.change_job(Method::Post, job_id, "/pause", None).await
    }

    pub async fn resume(
        &self,
        job_id: &str,
    ) -> Result<()> {
        self.change_job(Method::Post, job_id, "/resume", None).await
    }

    pub async fn move_to(
        &self,
        job_id: &str,
        position: u32,
    ) -> Result<()> {
        let body = body(&DownloadMoveRequestDto { position })?;
        self.change_job(Method::Post, job_id, "/move", body).await
    }

    pub async fn download_now(
        &self,
        job_id: &str,
    ) -> Result<()> {
        self.move_to(job_id, FRONT).await
    }

    pub async fn cancel(
        &self,
        job_id: &str,
    ) -> Result<()> {
        self.change_job(Method::Delete, job_id, "", None).await
    }

    pub async fn clear_finished(&self) -> Result<()> {
        self.send(NewRoute::Downloads, Method::Delete, DOWNLOADS_PATH, None)
            .await
            .map(drop)
    }

    pub async fn switch(
        &self,
        namespace: &str,
        selector: &str,
        variables: &Variables,
    ) -> Result<String> {
        let path = format!("/v0/arrow/{}/switch", namespace_segment(namespace));
        let body = body(&SwitchRequestDto {
            selector: selector.to_string(),
            variables: variables.clone(),
        })?;
        let answer = self
            .send(NewRoute::Switch, Method::Post, &path, body)
            .await?;
        let row = answer
            .data
            .as_ref()
            .and_then(|data| data["namespace"].as_str());
        Ok(row.map_or_else(|| with_selector(namespace, selector), Into::into))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{Call, FakeCoreApi};

    const CROWBAR: &str = "github.com/char2cs/crowbar@stable";

    fn setup(api: &FakeCoreApi) -> DownloadMutations {
        let api: Arc<dyn CoreApi> = Arc::new(api.clone());
        DownloadMutations::new(api.clone(), Host::new(api, Arc::default()))
    }

    fn call(
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Call {
        Call {
            method,
            path: path.into(),
            body,
        }
    }

    #[tokio::test]
    async fn every_button_of_the_queue_sends_its_own_request() {
        let api = FakeCoreApi::new();
        for (method, path) in [
            (Method::Post, "/v0/download/j/pause"),
            (Method::Post, "/v0/download/j/resume"),
            (Method::Post, "/v0/download/j/move"),
            (Method::Delete, "/v0/download/j"),
            (Method::Delete, "/v0/download"),
        ] {
            api.route_status(method, path, 200, None);
        }
        let downloads = setup(&api);
        downloads.pause("j").await.unwrap();
        downloads.resume("j").await.unwrap();
        downloads.move_to("j", 2).await.unwrap();
        downloads.download_now("j").await.unwrap();
        downloads.cancel("j").await.unwrap();
        downloads.clear_finished().await.unwrap();
        assert_eq!(
            api.calls(),
            vec![
                call(Method::Post, "/v0/download/j/pause", None),
                call(Method::Post, "/v0/download/j/resume", None),
                call(
                    Method::Post,
                    "/v0/download/j/move",
                    Some(json!({"position": 2}))
                ),
                call(
                    Method::Post,
                    "/v0/download/j/move",
                    Some(json!({"position": 0}))
                ),
                call(Method::Delete, "/v0/download/j", None),
                call(Method::Delete, "/v0/download", None),
            ]
        );
    }

    #[tokio::test]
    async fn a_switch_is_one_request_and_says_which_row_the_arrow_has_now() {
        let api = FakeCoreApi::with_examples().unwrap();
        let downloads = setup(&api);
        let variables = Variables::from([("PORT".to_string(), "80".to_string())]);
        let switched = downloads.switch(CROWBAR, "nightly", &variables).await;
        let nightly = "github.com/char2cs/crowbar@nightly";
        assert_eq!(switched.as_deref(), Ok(nightly));
        let path = "/v0/arrow/github.com%2Fchar2cs%2Fcrowbar%40stable/switch";
        assert_eq!(
            api.calls(),
            vec![call(
                Method::Post,
                path,
                Some(json!({"selector": "nightly", "variables": {"PORT": "80"}}))
            )]
        );
        let named = json!({"namespace": "github.com/char2cs/crowbar@nightly-latest"});
        api.route_status(Method::Post, path, 200, Some(named));
        let switched = downloads.switch(CROWBAR, "nightly", &variables).await;
        let latest = "github.com/char2cs/crowbar@nightly-latest";
        assert_eq!(switched.as_deref(), Ok(latest));
    }

    #[tokio::test]
    async fn a_host_without_the_route_is_remembered_as_one_that_cannot_switch() {
        let api = FakeCoreApi::new();
        let downloads = setup(&api);
        let refused = downloads.switch("a", "nightly", &Variables::new()).await;
        assert_eq!(refused.err(), Some(Error::OldCore));
        assert!(!downloads.host().supports(NewRoute::Switch));
        assert!(downloads.host().supports(NewRoute::Downloads));
    }
}
