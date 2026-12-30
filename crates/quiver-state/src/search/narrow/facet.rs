#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Facet {
    pub value: String,
    pub label: String,
    pub count: usize,
    pub is_chosen: bool,
}
