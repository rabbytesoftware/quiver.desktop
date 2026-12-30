#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AutoRegisterNote {
    Rejected(String),
    Pending,
    Normal,
}
