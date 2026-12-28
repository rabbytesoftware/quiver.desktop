use crate::domain::ArrowEntry;
use crate::library::rows::row_named;

pub struct TriedArrow<'a> {
    pub namespace: &'a str,
    pub name: &'a str,
    pub other_host: Option<&'a str>,
    pub entries: &'a [ArrowEntry],
}

impl TriedArrow<'_> {
    pub(super) fn name_of(
        &self,
        namespace: &str,
    ) -> Option<String> {
        row_named(self.entries, namespace).map(|entry| entry.name.clone())
    }
}
