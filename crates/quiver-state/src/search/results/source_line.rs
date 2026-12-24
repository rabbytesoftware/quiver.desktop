use crate::i18n::{en::design, Params, Translator};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceLine {
    pub sources: usize,
    pub unavailable: usize,
}

impl SourceLine {
    pub fn text(
        &self,
        tr: &Translator,
    ) -> String {
        match self.unavailable_part(tr) {
            None => self.sources_part(tr),
            Some(unavailable) => format!("{} · {unavailable}", self.sources_part(tr)),
        }
    }
    pub fn sources_part(
        &self,
        tr: &Translator,
    ) -> String {
        tr.t_count(design::SEARCH_SOURCES, self.sources)
    }
    pub fn unavailable_part(
        &self,
        tr: &Translator,
    ) -> Option<String> {
        (self.unavailable > 0)
            .then(|| tr.t_with(design::SEARCH_UNAVAILABLE, &Params::count(self.unavailable)))
    }
}
