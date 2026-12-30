use std::collections::BTreeMap;
use std::sync::Mutex;

use super::hold;
use crate::namespace::bare_namespace;

#[derive(Default)]
pub(super) struct Departures(Mutex<BTreeMap<(String, String), u64>>);

impl Departures {
    pub(super) fn count(
        &self,
        host: &str,
        arrow: &str,
    ) {
        let name = (host.to_string(), arrow.to_string());
        *hold(&self.0).entry(name).or_default() += 1;
    }

    pub(super) fn of(
        &self,
        host: &str,
        arrow: &str,
    ) -> u64 {
        let every_version = bare_namespace(arrow);
        let counted = hold(&self.0);
        [arrow, every_version]
            .into_iter()
            .filter_map(|name| counted.get(&(host.to_string(), name.to_string())))
            .sum()
    }
}
