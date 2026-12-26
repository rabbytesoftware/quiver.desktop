mod call;
mod fake_change;
mod fake_core_api;
mod fake_downloads;
pub mod fake_examples;
mod fake_queue;
mod fake_raw_fetch;
mod fake_state;
mod fake_stream;
mod fake_stream_handle;
mod fake_update;

use fake_state::FakeState;
use fake_state::Reply;
use fake_state::Responder;

pub use call::Call;
pub use fake_core_api::FakeCoreApi;
pub use fake_stream_handle::FakeStreamHandle;
