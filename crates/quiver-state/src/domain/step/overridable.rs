use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const DEFAULT: &str = "default";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Overridable<T> {
    Plain(T),
    PerPlatform(BTreeMap<String, T>),
}

impl<T> Overridable<T> {
    pub fn written(&self) -> Option<&T> {
        self.on(DEFAULT)
    }

    pub fn on_every_platform(&self) -> impl Iterator<Item = &T> {
        let (plain, by_platform) = match self {
            Self::Plain(value) => (Some(value), None),
            Self::PerPlatform(values) => (None, Some(values)),
        };
        plain
            .into_iter()
            .chain(by_platform.into_iter().flat_map(BTreeMap::values))
    }

    pub fn on(
        &self,
        platform: &str,
    ) -> Option<&T> {
        match self {
            Self::Plain(value) => Some(value),
            Self::PerPlatform(values) => values.get(platform).or_else(|| values.get(DEFAULT)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn per_platform(values: &[(&str, &'static str)]) -> Overridable<&'static str> {
        let owned = values
            .iter()
            .map(|(platform, value)| ((*platform).to_string(), *value));
        Overridable::PerPlatform(owned.collect())
    }

    #[test]
    fn a_platform_has_its_own_value_or_the_default() {
        let both = per_platform(&[("default", "a"), ("linux/amd64", "b")]);
        let one = per_platform(&[("linux/amd64", "b")]);
        for (value, platform, expected) in [
            (&Overridable::Plain("a"), "linux/amd64", Some(&"a")),
            (&both, "linux/amd64", Some(&"b")),
            (&both, "darwin/arm64", Some(&"a")),
            (&one, "darwin/arm64", None),
        ] {
            assert_eq!(value.on(platform), expected, "{value:?} {platform}");
        }
    }
}
