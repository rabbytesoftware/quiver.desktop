use std::sync::Arc;

pub type Sight = Arc<dyn Fn() -> bool + Send + Sync>;
