use super::RowLine;
use crate::arrow_details::StatusGlyph;
use crate::domain::DownloadJob;
use crate::downloads::{amounts, CardJob, CardStage, DownloadFacts, HostDownloads};
use crate::i18n::Translator;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowJob {
    pub card: CardJob,
    pub facts: DownloadFacts,
}

impl RowJob {
    pub(super) fn of(
        job: &DownloadJob,
        downloads: &HostDownloads,
    ) -> Self {
        let paused = downloads.is_paused(job);
        Self {
            card: CardJob::of(job, paused, str::to_owned),
            facts: DownloadFacts::of(job, downloads.progress.as_ref(), paused),
        }
    }

    pub(super) fn glyph(&self) -> StatusGlyph {
        self.card.stage.glyph()
    }

    pub(super) fn line(
        &self,
        tr: &Translator,
    ) -> Option<RowLine> {
        let is_at_a_step = self.card.has_started() && self.card.waits_for.is_none();
        match self.card.stage {
            CardStage::Downloading | CardStage::Paused => Some(self.received(tr)),
            CardStage::Installing if is_at_a_step => None,
            CardStage::Waiting | CardStage::Installing => {
                Some(RowLine::Words(self.card.short_text(tr)))
            }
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
