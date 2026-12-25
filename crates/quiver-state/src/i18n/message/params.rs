use std::collections::HashMap;

use super::Param;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Params(HashMap<&'static str, Param>);

impl Params {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(
        mut self,
        name: &'static str,
        value: impl Into<Param>,
    ) -> Self {
        self.0.insert(name, value.into());
        self
    }

    pub fn count(n: usize) -> Self {
        Self::new().with("count", n)
    }

    pub(crate) fn get(
        &self,
        name: &str,
    ) -> Option<&Param> {
        self.0.get(name)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
