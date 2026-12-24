use super::{AvailableVersion, QuiverPart, UpdateCard};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuiverUpdates {
    desktop: UpdateCard,
    core: UpdateCard,
}

impl QuiverUpdates {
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

    pub fn is_up_to_date(&self) -> bool {
        let cards = QuiverPart::ALL.map(|part| self.card(part));
        let is_open = |card: &&UpdateCard| card.is_check_sent || card.check_error.is_some();
        let rows = cards.iter().filter_map(|card| card.rows());
        let found = rows.map(|rows| rows.available).collect::<Vec<_>>();
        !cards.iter().any(is_open)
            && !found.iter().any(AvailableVersion::is_ahead)
            && found.contains(&AvailableVersion::UpToDate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::invoke::ActionFailure;
    use crate::domain::ArrowEntry;
    use crate::library::fixtures::plain;

    type Found = Result<Option<String>, ActionFailure>;

    fn card(found: Option<Found>) -> UpdateCard {
        let mut card = UpdateCard::default();
        card.entry = Some(ArrowEntry {
            version: "v1".into(),
            ..plain("github.com/acme/app@v1")
        });
        if let Some(found) = found {
            card.checked(found);
        }
        card
    }

    fn checking() -> UpdateCard {
        let mut card = card(None);
        card.begin_check();
        card
    }

    fn nothing_new() -> UpdateCard {
        card(Some(Ok(None)))
    }

    #[test]
    fn it_is_up_to_date_when_every_check_has_ended_and_found_nothing() {
        let failure = ActionFailure {
            status: None,
            message: "nope".into(),
        };
        for (desktop, core, is_up_to_date) in [
            (nothing_new(), nothing_new(), true),
            (UpdateCard::default(), nothing_new(), true),
            (card(None), nothing_new(), true),
            (card(None), card(None), false),
            (checking(), nothing_new(), false),
            (nothing_new(), checking(), false),
            (card(Some(Ok(Some("v2".into())))), nothing_new(), false),
            (card(Some(Err(failure))), nothing_new(), false),
        ] {
            let updates = QuiverUpdates { desktop, core };
            assert_eq!(updates.is_up_to_date(), is_up_to_date, "{updates:?}");
        }
    }

    #[test]
    fn what_is_catalogued_and_not_busy_can_be_checked() {
        use QuiverPart::{Core, Desktop};
        for (desktop, core, checkable) in [
            (card(None), card(None), vec![Desktop, Core]),
            (UpdateCard::default(), card(None), vec![Core]),
            (card(None), checking(), vec![Desktop]),
            (UpdateCard::default(), UpdateCard::default(), vec![]),
        ] {
            let updates = QuiverUpdates { desktop, core };
            assert_eq!(updates.checkable(), checkable, "{updates:?}");
        }
    }
}
