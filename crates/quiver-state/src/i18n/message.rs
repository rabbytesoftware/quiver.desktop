use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Key(&'static str);

impl Key {
    pub(crate) const fn new(id: &'static str) -> Self {
        Self(id)
    }

    pub const fn id(self) -> &'static str {
        self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Message {
    Text(&'static str),
    Plural {
        one: &'static str,
        other: &'static str,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Param {
    Text(String),
    Number(f64),
}

impl From<&str> for Param {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for Param {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<f64> for Param {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<usize> for Param {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

impl From<u32> for Param {
    fn from(value: u32) -> Self {
        Self::Number(f64::from(value))
    }
}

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
