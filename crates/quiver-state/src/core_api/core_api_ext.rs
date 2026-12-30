use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::{ApiError, CoreApi, Method};

#[async_trait]
pub trait CoreApiExt: CoreApi {
    async fn get_json(
        &self,
        path: &str,
    ) -> Result<Value, ApiError> {
        Ok(self
            .request(Method::Get, path, None)
            .await?
            .data
            .unwrap_or(Value::Null))
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<Option<Value>, ApiError> {
        Ok(self.request(method, path, body).await?.data)
    }

    async fn get<T: DeserializeOwned + Send>(
        &self,
        path: &str,
    ) -> crate::Result<T> {
        let value = self.get_json(path).await?;
        serde_json::from_value(value).map_err(|e| crate::Error::decode("response", e))
    }
}

impl<T: CoreApi + ?Sized> CoreApiExt for T {}
