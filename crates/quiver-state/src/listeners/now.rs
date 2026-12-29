use std::sync::Arc;

pub type Now = Arc<dyn Fn() -> i64 + Send + Sync>;
