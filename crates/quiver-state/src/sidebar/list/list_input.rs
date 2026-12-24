use crate::library::tree::LibraryTree;
use crate::library::LibraryArrow;
use crate::store::CatalogStatus;

pub struct ListInput<'a> {
    pub arrows: &'a [LibraryArrow],
    pub tree: &'a LibraryTree,
    pub catalog: CatalogStatus,
    pub show_self_components: bool,
}
