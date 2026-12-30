use crate::domain::AcceptedType;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInField {
    pub namespace: String,
    pub name: String,
    pub icon: Option<String>,
    pub accepts: Vec<AcceptedType>,
}
