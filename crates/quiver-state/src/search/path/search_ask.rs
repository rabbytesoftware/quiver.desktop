#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchAsk {
    pub words: String,
    pub extends: Option<String>,
}

impl From<&str> for SearchAsk {
    fn from(words: &str) -> Self {
        Self {
            words: words.to_owned(),
            extends: None,
        }
    }
}
