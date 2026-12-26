use serde::Deserialize;
use serde_json::Value;

use crate::core_api::{CoreApi, CoreApiExt};
use crate::namespace::namespace_segment;
use crate::{Error, Result};

#[derive(Deserialize)]
struct WholeManifestDto {
    manifest: Value,
}

pub async fn fetch_manifest_text(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<String> {
    let path = format!("/v0/arrow/{}/manifest", namespace_segment(namespace));
    let whole: WholeManifestDto = api.get(&path).await?;
    serde_json::to_string_pretty(&whole.manifest).map_err(|err| Error::Decode {
        what: "a manifest",
        message: err.to_string(),
    })
}
