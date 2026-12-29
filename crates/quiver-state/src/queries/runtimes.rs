use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::RuntimeUpdate;
use crate::dto::runtime::{to_runtime_update, RuntimeUpdateDto};
use crate::Result;

pub const RUNTIME_ENDPOINT: &str = "/v0/runtime";

pub async fn fetch_runtimes(api: &dyn CoreApi) -> Result<Vec<RuntimeUpdate>> {
    let runtimes: Vec<RuntimeUpdateDto> = api.get(RUNTIME_ENDPOINT).await?;
    Ok(runtimes.into_iter().map(to_runtime_update).collect())
}
