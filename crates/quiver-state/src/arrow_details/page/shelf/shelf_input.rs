use crate::domain::AcceptedType;
use crate::extensions::ExtensionsSection;
use crate::search::ResultsModel;

pub struct ShelfInput<'a> {
    pub app: &'a str,
    pub name: &'a str,
    pub accepts: &'a [AcceptedType],
    pub is_library_read: bool,
    pub section: &'a ExtensionsSection,
    pub words: &'a str,
    pub kind: Option<&'a str>,
    pub found: &'a ResultsModel,
}
