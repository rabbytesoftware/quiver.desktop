use super::PortField;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PortRow {
    pub field: PortField,
    pub value: Option<i64>,
    pub can_reset: bool,
    pub problem: Option<String>,
}
