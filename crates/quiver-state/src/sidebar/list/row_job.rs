use super::RowLine;
use crate::arrow_details::StatusGlyph;
use crate::domain::DownloadJob;
use crate::downloads::{amounts, CardJob, CardStage, DownloadFacts};
use crate::i18n::Translator;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowJob {
    pub card: CardJob,
    pub facts: DownloadFacts,
}

impl RowJob {
    pub(super) fn of(job: &DownloadJob) -> Self {
        Self {
            card: CardJob::of(job),
            facts: DownloadFacts::of(job),
        }
    }

    pub(super) fn glyph(&self) -> StatusGlyph {
        self.card.glyph()
    }

    pub(super) fn line(
        &self,
        tr: &Translator,
    ) -> Option<RowLine> {
        match self.card.stage {
            CardStage::Downloading | CardStage::Paused => Some(self.received(tr)),
            CardStage::Installing => None,
            CardStage::Waiting => Some(RowLine::Words(self.card.text(tr))),
        }
    }

    fn received(
        &self,
        tr: &Translator,
    ) -> RowLine {
        let amounts = amounts(&self.facts, tr);
        let text = amounts.short_text();
        match amounts.share {
            Some(fraction) => RowLine::Share {
                fraction,
                percent: text,
            },
            None => RowLine::Words(text),
        }
    }
}
