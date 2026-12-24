use super::writing::Writing;
use super::{hold, is_sensitive, SaveOutcome, SavedSettings, SecretName};
use crate::arrow_details::variable_form::validate;
use crate::domain::ArrowVariable;
use crate::Error;

pub struct Saving {
    settings: SavedSettings,
    host: String,
    arrow: String,
    departures: u64,
}

impl SavedSettings {
    pub fn start_saving(
        &self,
        host: &str,
        arrow: &str,
    ) -> Saving {
        Saving {
            settings: self.clone(),
            host: host.into(),
            arrow: arrow.into(),
            departures: self.departures.of(host, arrow),
        }
    }
}

impl Saving {
    pub(super) fn check(
        &self,
        _writing: &Writing,
    ) -> crate::Result<()> {
        match self.settings.departures.of(&self.host, &self.arrow) == self.departures {
            true => Ok(()),
            false => Err(Error::ArrowGone),
        }
    }

    fn put(
        &self,
        name: &SecretName,
        value: &str,
    ) -> crate::Result<()> {
        let writing = hold(&self.settings.writing);
        self.check(&writing)?;
        self.settings.put(&writing, name, value)
    }

    pub async fn save(
        &self,
        variable: &ArrowVariable,
        value: &str,
    ) -> crate::Result<SaveOutcome> {
        if let Some(invalid) = validate(variable, value) {
            return Err(Error::InvalidValue(invalid));
        }
        let name = SecretName::new(&self.host, &self.arrow, &variable.name);
        if is_sensitive(variable) && !value.is_empty() {
            return self.settings.store_secret(self, &name, value).await;
        }
        self.put(&name, value)?;
        drop(self.settings.clean_up(&self.host));
        Ok(SaveOutcome::Saved)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::saved_settings::tests::rig::*;
    use crate::saved_settings::SavedArrow;

    type Departure = fn(&SavedSettings) -> crate::Result<()>;

    const DEPARTURES: [Departure; 4] = [
        |saved| saved.forget(HOST, GAME),
        |saved| saved.move_to(HOST, GAME, NIGHTLY),
        |saved| saved.keep_library(HOST, &library(&[OTHER]), &[]),
        |saved| saved.keep_library(HOST, &library(&[BETA, OTHER]), &[]),
    ];

    #[test]
    fn what_is_left_to_save_is_refused_once_the_arrow_is_gone() {
        for leave in DEPARTURES {
            for (variable, value) in [(port(), "1"), (port(), ""), (token(), "new")] {
                let rig = rig();
                rig.read(&[GAME, OTHER], &[]);
                let saving = rig.saved.start_saving(HOST, GAME);
                leave(&rig.saved).unwrap();
                let answer = rig.wait(saving.save(&variable, value));
                assert_eq!(answer, Err(Error::ArrowGone));
                assert_eq!(rig.saved.of(HOST, GAME), SavedArrow::default());
                assert_eq!(rig.kept_secrets(), BTreeMap::new());
            }
        }
    }

    #[test]
    fn a_save_begins_while_something_else_is_written() {
        let rig = rig();
        rig.read(&[GAME, OTHER], &[]);
        let writing = hold(&rig.saved.writing);
        let saving = rig.saved.start_saving(HOST, GAME);
        drop(writing);
        let answer = rig.wait(saving.save(&port(), "1"));
        assert_eq!(answer, Ok(SaveOutcome::Saved));
    }

    #[test]
    fn an_arrow_that_came_back_is_saved_anew() {
        for leave in DEPARTURES {
            let rig = rig();
            rig.read(&[GAME, OTHER], &[]);
            leave(&rig.saved).unwrap();
            rig.read(&[GAME, OTHER], &[]);
            rig.fill(GAME, "one");
            assert_eq!(rig.held(GAME), filled("one"));
        }
    }

    #[test]
    fn another_arrow_that_leaves_does_not_stop_a_save() {
        let rig = rig();
        rig.read(&[GAME, OTHER], &[]);
        let saving = rig.saved.start_saving(HOST, GAME);
        rig.saved.forget(HOST, OTHER).unwrap();
        rig.saved.forget("remote", GAME).unwrap();
        rig.read(&[GAME], &[]);
        let answer = rig.wait(saving.save(&port(), "1"));
        assert_eq!(answer, Ok(SaveOutcome::Saved));
        assert_eq!(rig.held(GAME), values(&[("PORT", "1")]));
    }
}
