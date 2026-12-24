use crate::downloads::{CardStage, DownloadsPage};
use crate::i18n::en::arrow_page::downloads;
use crate::i18n::format::format_ordinal;
use crate::i18n::Translator;

impl DownloadsPage {
    pub fn places(
        &self,
        translator: &Translator,
    ) -> Vec<String> {
        let mut place = 0;
        self.waiting
            .iter()
            .map(|card| {
                if card.stage == CardStage::Installing {
                    return translator.t(card.stage.label(card.verb));
                }
                place += 1;
                match place {
                    1 => translator.t(downloads::NEXT),
                    _ => format_ordinal(place),
                }
            })
            .collect()
    }
}
