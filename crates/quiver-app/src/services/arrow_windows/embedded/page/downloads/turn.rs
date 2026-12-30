#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Turn {
    pub from: String,
    pub name: String,
}

impl Turn {
    pub fn repeats(
        &self,
        earlier: &Self,
    ) -> bool {
        self.from == earlier.from || self.name == earlier.name
    }
}
