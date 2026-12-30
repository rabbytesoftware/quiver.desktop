pub enum Refusal {
    NotThereYet(String),
    Failed(String),
}

impl From<String> for Refusal {
    fn from(reason: String) -> Self {
        Self::Failed(reason)
    }
}

impl From<Refusal> for String {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NotThereYet(reason) | Refusal::Failed(reason) => reason,
        }
    }
}
