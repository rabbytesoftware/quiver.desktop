use std::sync::Arc;

use futures_util::future::BoxFuture;

use super::schemas::ArrowCatalogRecord;

pub type ChangeFn = Arc<dyn Fn() + Send + Sync>;
pub type SeedErrorFn = Arc<dyn Fn(&crate::Error) + Send + Sync>;
pub type UpsertFn = Arc<dyn Fn(&str) + Send + Sync>;
pub type ReplacedFn = Arc<dyn Fn(&str, &str) + Send + Sync>;

pub type SeedFn =
    Arc<dyn Fn() -> BoxFuture<'static, crate::Result<Vec<ArrowCatalogRecord>>> + Send + Sync>;

pub struct SubscribeArrowStreamOptions {
    pub connection_id: String,
    pub seed: SeedFn,
    pub on_read: Option<ChangeFn>,
    pub on_change: Option<ChangeFn>,
    pub on_seed_error: Option<SeedErrorFn>,
    pub on_unversioned_upsert: Option<UpsertFn>,
    pub on_reconnect: Option<ChangeFn>,
    pub on_replaced: Option<ReplacedFn>,
    pub on_removed: Option<UpsertFn>,
}
