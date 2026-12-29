mod asked_switch;
mod moving;

use std::collections::{BTreeMap, BTreeSet};

pub(super) use asked_switch::AskedSwitch;

use super::{hold, SavedSettings};
use crate::version_switch::{Departure, SwitchFacts};

fn key(
    host: &str,
    arrow: &str,
) -> (String, String) {
    (host.to_owned(), arrow.to_owned())
}

impl SavedSettings {
    pub fn begin_switch(
        &self,
        host: &str,
        from: &str,
        to: &str,
    ) -> crate::Result<()> {
        let mut writing = hold(&self.writing);
        self.change_if_listed(&writing, host, |saved, _| {
            saved.switches.insert(from.into(), to.into());
        })?;
        let asked = &mut writing.asked_switches;
        asked.insert(key(host, from), AskedSwitch::Sent);
        Ok(())
    }

    pub fn switch_goes_to(
        &self,
        host: &str,
        from: &str,
        to: &str,
    ) -> crate::Result<()> {
        self.switch_goes_on(host, from);
        self.change_host(host, |saved| {
            let noted = saved.switches.get_mut(from);
            noted.into_iter().for_each(|noted| *noted = to.into());
        })
    }

    pub fn switch_goes_on(
        &self,
        host: &str,
        from: &str,
    ) {
        let mut writing = hold(&self.writing);
        let asked = writing.asked_switches.get_mut(&key(host, from));
        asked.into_iter().for_each(|it| *it = AskedSwitch::GoesOn);
    }

    pub fn switch_was_refused(
        &self,
        host: &str,
        from: &str,
    ) {
        let mut writing = hold(&self.writing);
        let asked = writing.asked_switches.get_mut(&key(host, from));
        asked.into_iter().for_each(|it| *it = AskedSwitch::Refused);
    }

    pub fn switches(
        &self,
        host: &str,
    ) -> BTreeMap<String, String> {
        let saved = self.read_host(host);
        let saved = saved.inspect_err(|err| log::error!("saved settings: {err}"));
        saved.unwrap_or_default().switches
    }

    pub fn switched_from(
        &self,
        host: &str,
        row: &str,
    ) -> Option<String> {
        let mut noted = self.switches(host).into_iter();
        let is_sent = |from: &str| self.asked_switch(host, from) == Some(AskedSwitch::Sent);
        let found = noted.find(|(from, to)| to == row && is_sent(from));
        found.map(|(from, _)| from)
    }

    fn asked_switch(
        &self,
        host: &str,
        from: &str,
    ) -> Option<AskedSwitch> {
        let writing = hold(&self.writing);
        writing.asked_switches.get(&key(host, from)).copied()
    }

    fn is_no_longer_new(
        &self,
        host: &str,
        from: &str,
    ) {
        let mut writing = hold(&self.writing);
        let key = key(host, from);
        if writing.asked_switches.get(&key) == Some(&AskedSwitch::GoesOn) {
            writing.asked_switches.remove(&key);
        }
    }

    fn end_switch(
        &self,
        host: &str,
        from: &str,
    ) -> crate::Result<()> {
        hold(&self.writing).asked_switches.remove(&key(host, from));
        self.change_host(host, |saved| {
            saved.switches.remove(from);
        })
    }

    pub fn follow_departure(
        &self,
        host: &str,
        arrow: &str,
        there: &BTreeSet<String>,
        came: &BTreeSet<String>,
    ) -> crate::Result<Departure> {
        let saved = self.read_host(host)?;
        let facts = SwitchFacts {
            noted: saved.switches.get(arrow).map(String::as_str),
            is_asked_here: self
                .asked_switch(host, arrow)
                .is_some_and(AskedSwitch::may_replace),
            there,
            came,
        };
        let departure = facts.departure(arrow, |to| self.holds(&saved, host, to));
        match &departure {
            Departure::Left => self.forget(host, arrow)?,
            Departure::SwitchedTo(to) => {
                self.move_to(host, arrow, to)?;
                self.end_switch(host, arrow)?;
            }
            Departure::Unclear => {
                self.hold_what_has_values(host, &[arrow.to_owned()].into())?;
                self.leave_library(&hold(&self.writing), host, arrow)?;
            }
        }
        Ok(departure)
    }

    pub(super) fn follow_noted(
        &self,
        host: &str,
        library: &BTreeSet<String>,
    ) -> crate::Result<()> {
        for (from, to) in self.switches(host) {
            let asked = self.asked_switch(host, &from);
            if library.contains(&from) && asked != Some(AskedSwitch::Refused) {
                self.is_no_longer_new(host, &from);
                continue;
            }
            let has_gone = !library.contains(&from) && library.contains(&to);
            let is_free = !self.holds(&self.read_host(host)?, host, &to);
            if has_gone && (asked.is_some_and(AskedSwitch::may_replace) || is_free) {
                self.move_to(host, &from, &to)?;
            }
            self.end_switch(host, &from)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
