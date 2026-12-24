use super::{AvailableVersion, NothingNew, QuiverPart, UpdateCard};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuiverUpdates {
    desktop: UpdateCard,
    core: UpdateCard,
    round: Vec<QuiverPart>,
}

impl QuiverUpdates {
    pub fn of_another_visit(&self) -> Self {
        Self {
            desktop: self.desktop.of_another_visit(),
            core: self.core.of_another_visit(),
            round: Vec::new(),
        }
    }

    pub fn card(
        &self,
        part: QuiverPart,
    ) -> &UpdateCard {
        match part {
            QuiverPart::Desktop => &self.desktop,
            QuiverPart::Core => &self.core,
        }
    }

    pub fn card_mut(
        &mut self,
        part: QuiverPart,
    ) -> &mut UpdateCard {
        match part {
            QuiverPart::Desktop => &mut self.desktop,
            QuiverPart::Core => &mut self.core,
        }
    }

    pub fn checkable(&self) -> Vec<QuiverPart> {
        let can_check = |part: &QuiverPart| {
            let rows = self.card(*part).rows();
            rows.is_some_and(|rows| rows.can_check)
        };
        QuiverPart::ALL.into_iter().filter(can_check).collect()
    }

    pub fn begin_check(
        &mut self,
        part: QuiverPart,
    ) {
        if self.is_checking() {
            self.round.retain(|other| *other != part);
        } else {
            self.round.clear();
        }
        self.round.push(part);
        self.card_mut(part).begin_check();
    }

    pub fn nothing_new(&self) -> Option<NothingNew> {
        if self.is_checking() || !self.round.iter().all(|part| self.is_current(*part)) {
            return None;
        }
        match self.round.as_slice() {
            [] => None,
            [part] => Some(NothingNew::InPart(*part)),
            _ => Some(NothingNew::InQuiver),
        }
    }

    fn is_checking(&self) -> bool {
        self.desktop.is_check_sent || self.core.is_check_sent
    }

    fn is_current(
        &self,
        part: QuiverPart,
    ) -> bool {
        let card = self.card(part);
        let rows = card.rows();
        let is_known = rows.is_some_and(|rows| rows.available == AvailableVersion::UpToDate);
        is_known && card.check_error.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ReadRow, Release};
    use super::*;
    use crate::arrow_details::invoke::ActionFailure;
    use crate::domain::{ArrowEntry, ArrowState};
    use crate::library::fixtures::plain;
    use QuiverPart::{Core, Desktop};

    fn card() -> UpdateCard {
        let mut card = UpdateCard::default();
        card.entry = Some(ArrowEntry {
            version: "v1".into(),
            ..plain("github.com/acme/app@v1")
        });
        card
    }

    fn both() -> QuiverUpdates {
        QuiverUpdates {
            desktop: card(),
            core: card(),
            round: Vec::new(),
        }
    }

    fn after(
        answers: Vec<(QuiverPart, Result<Option<Release>, ActionFailure>)>
    ) -> Option<NothingNew> {
        let mut updates = both();
        for (part, _) in &answers {
            updates.begin_check(*part);
        }
        for (part, found) in answers {
            assert_eq!(updates.nothing_new(), None, "{part:?} is still asked");
            updates.card_mut(part).checked(found);
        }
        updates.nothing_new()
    }

    #[test]
    fn it_names_quiver_only_when_both_parts_were_checked_and_have_nothing_new() {
        let failure = ActionFailure {
            status: None,
            message: "nope".into(),
        };
        let ahead = || Ok(Some(Release::named("v2")));
        for (answers, wanted) in [
            (
                vec![(Desktop, Ok(None)), (Core, Ok(None))],
                Some(NothingNew::InQuiver),
            ),
            (vec![(Core, Ok(None))], Some(NothingNew::InPart(Core))),
            (vec![(Desktop, Ok(None))], Some(NothingNew::InPart(Desktop))),
            (vec![(Desktop, ahead()), (Core, Ok(None))], None),
            (vec![(Desktop, Err(failure)), (Core, Ok(None))], None),
            (vec![(Core, ahead())], None),
            (vec![], None),
        ] {
            assert_eq!(after(answers.clone()), wanted, "{answers:?}");
        }
    }

    #[test]
    fn a_tag_that_moved_is_something_new() {
        let nightly = |commit| Release::at("nightly-latest", commit);
        for (found, wanted) in [
            (Some(nightly("b2")), None),
            (Some(nightly("a1")), Some(NothingNew::InPart(Core))),
            (None, Some(NothingNew::InPart(Core))),
        ] {
            let mut updates = both();
            let card = updates.card_mut(Core);
            card.entry.as_mut().unwrap().version = "nightly-latest".into();
            let row = ReadRow {
                commit: "a1".into(),
                ..ReadRow::default()
            };
            card.reads.answered(Some(row), None);
            updates.begin_check(Core);
            updates.card_mut(Core).checked(Ok(found.clone()));
            assert_eq!(updates.nothing_new(), wanted, "{found:?}");
        }
    }

    #[test]
    fn a_later_check_of_one_part_says_nothing_of_the_other() {
        let mut updates = both();
        for part in QuiverPart::ALL {
            updates.begin_check(part);
        }
        for part in QuiverPart::ALL {
            updates.card_mut(part).checked(Ok(None));
        }
        updates.begin_check(Core);
        updates.card_mut(Core).checked(Ok(None));
        assert_eq!(updates.nothing_new(), Some(NothingNew::InPart(Core)));
    }

    #[test]
    fn what_is_catalogued_and_not_busy_can_be_checked() {
        let checking = || {
            let mut card = card();
            card.begin_check();
            card
        };
        let updating = || {
            let mut card = card();
            card.entry.as_mut().unwrap().state = ArrowState::Updating;
            card
        };
        for (desktop, core, checkable) in [
            (card(), card(), vec![Desktop, Core]),
            (UpdateCard::default(), card(), vec![Core]),
            (updating(), card(), vec![Core]),
            (card(), checking(), vec![Desktop]),
            (UpdateCard::default(), UpdateCard::default(), vec![]),
        ] {
            let updates = QuiverUpdates {
                desktop,
                core,
                round: Vec::new(),
            };
            assert_eq!(updates.checkable(), checkable, "{updates:?}");
        }
    }
}
