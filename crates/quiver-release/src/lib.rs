#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod asset;
pub mod build_info;
mod checksum;
mod error;
mod http;
mod page;
mod resolve;
mod select;

pub use asset::{ReleaseAsset, ResolvedAsset};
pub use checksum::{checksum_manifest_url, digest_hex, expected_sum};
pub use error::{kind, Error, Result};
pub use resolve::{resolve, resolve_own_release, DEFAULT_ORIGIN, DEFAULT_REPO};
pub use select::select_asset;
