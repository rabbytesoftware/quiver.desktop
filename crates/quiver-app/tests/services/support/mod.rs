mod asked;
mod fake_daemon;
mod local_setup;
mod recorded;
mod remote_daemon;
mod replay;
mod reply;

use std::sync::Arc;

pub use fake_daemon::FakeDaemon;
pub use local_setup::LocalSetup;
pub use recorded::Recorded;
pub use remote_daemon::remote_daemon;
pub use reply::Reply;

pub type Routes = Arc<dyn Fn(&Recorded) -> Reply + Send + Sync>;

pub fn accept_everything() -> Routes {
    Arc::new(|_| Reply::Json(200, r#"{"success":true,"data":null}"#.into()))
}
