use std::collections::{BTreeMap, BTreeSet};

use super::SecretName;
use crate::namespace::bare_namespace;

#[derive(Default)]
pub(super) struct Writing {
    pub(super) removals_under_way: BTreeSet<String>,
    pub(super) removed_hosts: BTreeSet<String>,
    pub(super) accounts_in_use: BTreeSet<SecretName>,
    departures: BTreeMap<(String, String), u64>,
}

impl Writing {
    pub(super) fn count_departure(
        &mut self,
        host: &str,
        arrow: &str,
    ) {
        let name = (host.to_string(), arrow.to_string());
        *self.departures.entry(name).or_default() += 1;
    }

    pub(super) fn departures_of(
        &self,
        host: &str,
        arrow: &str,
    ) -> u64 {
        let every_version = bare_namespace(arrow);
        [arrow, every_version]
            .into_iter()
            .filter_map(|name| self.departures.get(&(host.to_string(), name.to_string())))
            .sum()
    }
}
