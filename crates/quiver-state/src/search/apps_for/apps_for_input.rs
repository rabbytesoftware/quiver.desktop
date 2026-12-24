use crate::domain::SearchEntry;
use crate::library::LibraryArrow;
use crate::tile::MarksBook;

#[derive(Clone, Copy, Debug)]
pub struct AppsForInput<'a> {
    pub answer: &'a [SearchEntry],
    pub marks: &'a MarksBook,
    pub library: &'a [LibraryArrow],
    pub words: &'a str,
    pub filter: &'a str,
}
