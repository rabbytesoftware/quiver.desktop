//! The on-disk-capable entity cache behind the sidebar catalog (`src/lib/persistence`). IndexedDB
//! became an in-memory map with a pluggable snapshot; everything best-effort, as before.

mod aside_name;
mod asked_versions;
pub mod entity_cache;
pub mod entity_stream;
#[cfg(any(test, feature = "testing"))]
mod in_memory_key_value_store;
pub mod key_value;
mod live_record;
mod recoverable_store;
pub mod schemas;
mod stream_options;
pub mod version;

pub use aside_name::{aside_name, original_name};
pub use entity_cache::EntityCache;
#[cfg(any(test, feature = "testing"))]
pub use in_memory_key_value_store::InMemoryKeyValueStore;
pub use key_value::KeyValueStore;
pub use recoverable_store::RecoverableStore;
pub use schemas::ArrowCatalogRecord;

#[cfg(test)]
mod entity_stream_tests;
