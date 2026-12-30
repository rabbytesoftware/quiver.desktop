#[derive(Clone, PartialEq, Debug)]
pub enum FieldKind {
    Text,
    Secret,
    Switch,
    Select(Vec<String>),
    Number { min: Option<f64>, max: Option<f64> },
}
