use super::FacetKind;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Selection {
    pub extension_type: Option<String>,
    pub tag: Vec<String>,
    pub host: Vec<String>,
}

impl Selection {
    pub fn chosen(
        &self,
        kind: FacetKind,
    ) -> &[String] {
        match kind {
            FacetKind::Type => self.extension_type.as_slice(),
            FacetKind::Tag => &self.tag,
            FacetKind::Host => &self.host,
        }
    }

    pub fn has(
        &self,
        kind: FacetKind,
        value: &str,
    ) -> bool {
        self.chosen(kind).iter().any(|chosen| chosen == value)
    }
}
