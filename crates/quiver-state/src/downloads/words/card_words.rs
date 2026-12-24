use super::line;
use crate::downloads::{amounts, size_text, DownloadCard};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::{Params, Translator};

impl DownloadCard {
    pub fn line(
        &self,
        translator: &Translator,
    ) -> String {
        line(self.verb, &self.version, translator)
    }

    pub fn facts_text(
        &self,
        translator: &Translator,
    ) -> Vec<String> {
        let amounts = amounts(&self.facts, translator);
        let stage = translator.t(self.stage.label(self.verb));
        let step = self.step.as_ref().map(|step| step.text(translator));
        let size = Params::new().with("size", amounts.received);
        let on_disk = translator.t_with(downloads::ON_DISK, &size);
        [
            Some(stage),
            step,
            amounts.rate,
            amounts.time_left,
            Some(on_disk),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    pub fn amount_text(
        &self,
        translator: &Translator,
    ) -> String {
        let amounts = amounts(&self.facts, translator);
        let Some(total) = amounts.total else {
            return amounts.received;
        };
        let both = Params::new()
            .with("received", amounts.received)
            .with("total", total);
        translator.t_with(downloads::OF_TOTAL, &both)
    }

    pub fn waiting_text(
        &self,
        translator: &Translator,
    ) -> String {
        let step = self.step.as_ref().map(|step| step.text(translator));
        step.or_else(|| self.facts.total.map(size_text))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DownloadVerb;
    use crate::downloads::{CardStage, DownloadFacts, JobStep};
    use crate::tile::TileInput;

    const RECEIVED: u64 = 45_400_000;
    const RATE: u64 = 3_200_000;

    fn card(
        stage: CardStage,
        total: Option<u64>,
        step: Option<JobStep>,
    ) -> DownloadCard {
        let is_downloading = stage == CardStage::Downloading;
        DownloadCard {
            job_id: "1".into(),
            namespace: "github.com/x/a@v2".into(),
            tile: TileInput::arrow("github.com/x/a@v2", "A"),
            verb: DownloadVerb::Install,
            version: "v2".into(),
            stage,
            facts: DownloadFacts {
                received: RECEIVED,
                total,
                rate: is_downloading.then_some(RATE),
                eta_seconds: total.filter(|_| is_downloading).map(|_| 38),
            },
            step,
            buttons: Vec::new(),
            is_moving: false,
        }
    }

    #[test]
    fn the_large_card_says_how_far_it_is_and_never_guesses_a_total() {
        let words = Translator::default();
        let step = JobStep {
            number: 2,
            total: 4,
            title: "Unpacking".into(),
        };
        let total = Some(168_000_000);
        for (card, facts, amount) in [
            (
                card(CardStage::Downloading, total, None),
                vec!["Downloading", "3.2 MB/s", "38 s left", "45.4 MB on disk"],
                "45.4 MB of 168.0 MB",
            ),
            (
                card(CardStage::Downloading, None, None),
                vec!["Downloading", "3.2 MB/s", "45.4 MB on disk"],
                "45.4 MB",
            ),
            (
                card(CardStage::Paused, total, None),
                vec!["Paused", "45.4 MB on disk"],
                "45.4 MB of 168.0 MB",
            ),
            (
                card(CardStage::Installing, total, Some(step)),
                vec!["Installing", "2/4 - Unpacking", "45.4 MB on disk"],
                "45.4 MB of 168.0 MB",
            ),
        ] {
            assert_eq!(card.facts_text(&words), facts);
            assert_eq!(card.amount_text(&words), amount);
            assert_eq!(card.line(&words), "Install · v2");
        }
    }

    #[test]
    fn a_waiting_card_says_its_size_if_it_is_known() {
        let words = Translator::default();
        for (total, said) in [(Some(168_000_000), "168.0 MB"), (None, "")] {
            let card = card(CardStage::Waiting, total, None);
            assert_eq!(card.waiting_text(&words), said);
        }
    }
}
