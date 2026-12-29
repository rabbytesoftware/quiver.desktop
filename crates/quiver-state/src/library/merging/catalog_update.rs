use std::collections::BTreeMap;

use super::ReplacedRow;
use crate::domain::ArrowEntry;
use crate::store::CatalogStatus;

#[derive(Clone, Copy, Debug)]
pub struct CatalogUpdate<'a> {
    pub host: &'a str,
    pub status: CatalogStatus,
    pub arrows: &'a [ArrowEntry],
    pub replaced: &'a [ReplacedRow],
    pub switches: &'a BTreeMap<String, String>,
}

impl CatalogUpdate<'_> {
    pub const NO_SWITCHES: &'static BTreeMap<String, String> = &BTreeMap::new();
}
