use std::collections::HashSet;

#[derive(Default)]
pub(super) struct AskedVersions {
    asked_for: HashSet<String>,
    unlisted: HashSet<String>,
}

impl AskedVersions {
    pub(super) fn should_ask_for(
        &mut self,
        namespace: &str,
    ) -> bool {
        if self.unlisted.contains(namespace) {
            return false;
        }
        self.asked_for.insert(namespace.to_string());
        true
    }

    pub(super) fn note_listed(
        &mut self,
        listed: &HashSet<&str>,
    ) {
        self.unlisted.extend(std::mem::take(&mut self.asked_for));
        self.unlisted
            .retain(|namespace| !listed.contains(namespace.as_str()));
    }
}
