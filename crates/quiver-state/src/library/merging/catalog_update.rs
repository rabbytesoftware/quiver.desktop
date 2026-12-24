use super::ReplacedRow;
use crate::library::LibraryArrow;
use crate::store::CatalogStatus;

#[derive(Clone, Copy, Debug)]
pub struct CatalogUpdate<'a> {
    pub host: &'a str,
    pub status: CatalogStatus,
    pub arrows: &'a [LibraryArrow],
    pub replaced: &'a [ReplacedRow],
}
