use super::{line, CardFacts};
use crate::downloads::{amounts, size_text, Amounts, DownloadCard};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::{Params, Translator};

fn size_of(
    amounts: &Amounts,
    translator: &Translator,
) -> String {
    let received = amounts.received.as_str();
    let Some(total) = amounts.total.as_deref() else {
        return received.to_owned();
    };
    let both = Params::new()
        .with("received", received)
        .with("total", total);
    translator.t_with(downloads::OF_TOTAL, &both)
}

impl DownloadCard {
    pub fn line(
        &self,
        translator: &Translator,
    ) -> String {
        line(self.job.verb, &self.version, translator)
    }

    pub fn facts_text(
        &self,
        translator: &Translator,
    ) -> CardFacts {
        let amounts = amounts(&self.facts, translator);
        CardFacts {
            stage: self.job.text(translator),
            kept_end: self.job.kept_end(translator),
            step: self.step.as_ref().map(|step| step.text(translator)),
            size: size_of(&amounts, translator),
            speed: amounts.rate,
            time_left: amounts.time_left,
        }
    }

    pub fn waiting_text(
        &self,
        translator: &Translator,
    ) -> String {
        if self.job.waits_for.is_some() {
            return self.job.text(translator);
        }
        let step = self.step.as_ref().map(|step| step.text(translator));
        step.or_else(|| self.facts.total.map(size_text))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrow_details::steps::StepTitle;
    use crate::domain::DownloadVerb;
    use crate::downloads::{CardJob, CardStage, DownloadFacts, JobStep};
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
            address: "github.com/x/a@v2".into(),
            tile: TileInput::arrow("github.com/x/a@v2", "A"),
            version: "v2".into(),
            job: CardJob {
                stage,
                verb: DownloadVerb::Install,
                waits_for: None,
            },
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
            title: StepTitle::Own("Unpacking".into()),
        };
        let total = Some(168_000_000);
        let facts = |stage: &str, size: &str| CardFacts {
            stage: stage.into(),
            size: size.into(),
            ..CardFacts::default()
        };
        let of_total = "45.4 MB of 168.0 MB";
        for (card, facts) in [
            (
                card(CardStage::Downloading, total, None),
                CardFacts {
                    speed: Some("3.2 MB/s".into()),
                    time_left: Some("38 s left".into()),
                    ..facts("Downloading", of_total)
                },
            ),
            (
                card(CardStage::Downloading, None, None),
                CardFacts {
                    speed: Some("3.2 MB/s".into()),
                    ..facts("Downloading", "45.4 MB")
                },
            ),
            (
                card(CardStage::Paused, total, None),
                facts("Paused", of_total),
            ),
            (
                card(CardStage::Installing, total, Some(step)),
                CardFacts {
                    step: Some("2/4 - Unpacking".into()),
                    ..facts("Installing", of_total)
                },
            ),
        ] {
            assert_eq!(card.facts_text(&words), facts);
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
