use super::super::narrow::{Facet, FacetKind};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FacetColumn {
    pub types: Vec<Facet>,
    pub tags: Vec<Facet>,
    pub hosts: Vec<Facet>,
}

impl FacetColumn {
    pub fn groups(&self) -> [(FacetKind, &[Facet]); 3] {
        [
            (FacetKind::Type, &self.types),
            (FacetKind::Tag, &self.tags),
            (FacetKind::Host, &self.hosts),
        ]
    }
}
