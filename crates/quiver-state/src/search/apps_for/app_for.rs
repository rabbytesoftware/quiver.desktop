use super::super::path::{AppInField, SearchPath};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppFor {
    pub app: AppInField,
    pub matches: usize,
}

impl AppFor {
    pub fn is_dim(&self) -> bool {
        self.matches == 0
    }

    pub fn opens(
        &self,
        words: &str,
    ) -> SearchPath {
        let kept = match self.matches {
            0 => "",
            _ => words,
        };
        SearchPath::in_app(self.app.clone(), kept)
    }
}
