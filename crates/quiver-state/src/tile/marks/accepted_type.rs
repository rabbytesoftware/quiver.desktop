use crate::dto::extension::AcceptedTypeDto;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedType {
    pub key: String,
    pub label: String,
    pub plural: String,
}

impl AcceptedType {
    pub fn read_all(accepts: Option<&[AcceptedTypeDto]>) -> Vec<Self> {
        accepts
            .unwrap_or_default()
            .iter()
            .map(|accepted| Self {
                key: accepted.key.clone(),
                label: accepted.label.clone(),
                plural: accepted.plural.clone(),
            })
            .collect()
    }
}
