use std::collections::BTreeMap;

use super::{AvailableVersion, NothingNew, QuiverPart, UpdateCard};
use crate::domain::ArrowEntry;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuiverUpdates {
    desktop: UpdateCard,
    core: UpdateCard,
    round: Vec<QuiverPart>,
    host: String,
    on_their_way: BTreeMap<(String, String), UpdateCard>,
}

impl QuiverUpdates {
    pub fn visit(
        &mut self,
        host: &str,
    ) {
        for part in QuiverPart::ALL {
            let left = self.leave(part);
            *self.card_mut(part) = UpdateCard::default().after(&left);
        }
        self.host = host.to_owned();
        self.round.clear();
    }

    pub fn show(
        &mut self,
        part: QuiverPart,
        entry: Option<ArrowEntry>,
    ) -> Option<String> {
        if let Some(entry) = &entry {
            self.turn_to(part, &entry.namespace);
        }
        self.card_mut(part).show(entry)
    }

    pub fn is_showing(
        &self,
        part: QuiverPart,
        host: &str,
        row: &str,
    ) -> bool {
        self.host == host && self.card(part).is_for(row)
    }

    pub fn begin_update(
        &mut self,
        part: QuiverPart,
        host: &str,
        row: &str,
    ) {
        if self.is_showing(part, host, row) {
            return self.card_mut(part).begin_update();
        }
        let mut card = UpdateCard::default();
        card.begin_update();
        let key = (host.to_owned(), row.to_owned());
        self.on_their_way.insert(key, card);
    }

    pub fn answer_came(
        &mut self,
        host: &str,
        row: &str,
    ) {
        self.on_their_way.remove(&(host.to_owned(), row.to_owned()));
    }

    fn turn_to(
        &mut self,
        part: QuiverPart,
        row: &str,
    ) {
        if self.card(part).row() == Some(row) {
            return;
        }
        let left = self.leave(part);
        let kept = self
            .on_their_way
            .remove(&(self.host.clone(), row.to_owned()));
        *self.card_mut(part) = kept.unwrap_or_default().after(&left);
    }

    fn leave(
        &mut self,
        part: QuiverPart,
    ) -> UpdateCard {
        let left = self.card(part).clone();
        if let Some(row) = left.row().filter(|_| left.is_update_sent) {
            let key = (self.host.clone(), row.to_owned());
            self.on_their_way
                .insert(key, left.clone().while_it_is_away());
        }
        left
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
    use crate::domain::ArrowState;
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
            ..QuiverUpdates::default()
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
                ..QuiverUpdates::default()
            };
            assert_eq!(updates.checkable(), checkable, "{updates:?}");
        }
    }

    fn row(namespace: &str) -> Option<ArrowEntry> {
        Some(ArrowEntry {
            version: "v1".into(),
            ..plain(namespace)
        })
    }

    const A: &str = "github.com/acme/app@v1";
    const B: &str = "github.com/acme/app@v2";

    fn shown_on(host: &str) -> QuiverUpdates {
        let mut updates = QuiverUpdates::default();
        updates.visit(host);
        assert_eq!(updates.show(Core, row(A)), Some(A.into()));
        updates
    }

    #[test]
    fn a_card_begins_anew_with_another_row_of_the_part() {
        let mut updates = shown_on("local");
        updates.card_mut(Core).begin_check();
        let older = updates.card_mut(Core).reads.begin();
        assert_eq!(updates.show(Core, row(B)), Some(B.into()));
        let card = updates.card_mut(Core);
        assert!(card.is_for(B) && !card.is_for(A) && !card.is_check_sent);
        assert!(card.reads.begin() > older);
    }

    #[test]
    fn an_update_on_its_way_is_kept_for_its_row_and_its_host() {
        for (row_between, host_between) in [(B, "local"), (A, "lab"), (B, "lab")] {
            for has_answer in [false, true] {
                let mut updates = shown_on("local");
                updates.card_mut(Core).begin_update();
                updates.visit(host_between);
                updates.show(Core, row(row_between));
                let is_the_same = (row_between, host_between) == (A, "local");
                assert_eq!(updates.card(Core).is_update_sent, is_the_same);
                if has_answer {
                    updates.answer_came("local", A);
                }
                updates.visit("local");
                assert_eq!(updates.show(Core, row(A)), Some(A.into()));
                let is_on_its_way = updates.card(Core).is_update_sent;
                assert_eq!(is_on_its_way, !has_answer, "{row_between} {host_between}");
            }
        }
    }

    #[test]
    fn an_update_of_a_row_that_is_not_shown_waits_with_its_own_row() {
        for (host, namespace, is_shown) in
            [("local", A, true), ("local", B, false), ("lab", A, false)]
        {
            let mut updates = shown_on("local");
            assert_eq!(updates.is_showing(Core, host, namespace), is_shown);
            updates.begin_update(Core, host, namespace);
            assert_eq!(updates.card(Core).is_update_sent, is_shown);
            updates.visit(host);
            updates.show(Core, row(namespace));
            assert!(updates.card(Core).is_update_sent, "{host} {namespace}");
        }
    }
}
