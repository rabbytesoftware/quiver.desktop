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

    pub(super) fn is_at_rest(&self) -> bool {
        let row = row_named(self.entries, self.namespace);
        row.is_some_and(|row| row.state.has_stopped())
    }
}
