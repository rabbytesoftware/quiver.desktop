mod api_error;
mod api_result;
mod close_info;
mod core_api_ext;
mod core_stream;
#[cfg(any(test, feature = "testing"))]
mod fake;
mod method;
mod pinned_api;
mod stream_event;

use async_trait::async_trait;
use serde_json::Value;

pub use api_error::ApiError;
pub use api_result::ApiResult;
pub use close_info::CloseInfo;
pub use core_api_ext::CoreApiExt;
pub use core_stream::CoreStream;
#[cfg(any(test, feature = "testing"))]
pub use fake::{fake_examples, Call, FakeCoreApi, FakeStreamHandle};
pub use method::Method;
pub use pinned_api::PinnedApi;
pub use stream_event::StreamEvent;

#[async_trait]
pub trait CoreApi: Send + Sync {
    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<ApiResult<Option<Value>>, ApiError>;

    async fn open_stream(
        &self,
        path: &str,
    ) -> Result<Box<dyn CoreStream>, ApiError>;

    async fn pin(&self) -> PinnedApi;

    async fn is_reachable(&self) -> bool;
}
