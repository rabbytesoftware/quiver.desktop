use super::{LibraryRead, ReplacedRow};
use crate::domain::ArrowEntry;
use crate::store::CatalogStatus;

#[derive(Clone, Copy, Debug)]
pub struct CatalogUpdate<'a> {
    pub host: &'a str,
    pub status: CatalogStatus,
    pub arrows: &'a [ArrowEntry],
    pub replaced: &'a [ReplacedRow],
    pub read: LibraryRead<'a>,
}
