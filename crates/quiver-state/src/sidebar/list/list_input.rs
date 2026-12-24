use crate::domain::ArrowEntry;
use crate::library::tree::LibraryTree;
use crate::store::CatalogStatus;

pub struct ListInput<'a> {
    pub arrows: &'a [ArrowEntry],
    pub tree: &'a LibraryTree,
    pub catalog: CatalogStatus,
    pub show_self_components: bool,
}
