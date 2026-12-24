use crate::domain::DiscoverySummary;
use crate::i18n::{en::design, Params, Translator};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SourceLine {
    pub sources: usize,
    pub unavailable: usize,
}

impl SourceLine {
    pub(super) fn of(summary: &DiscoverySummary) -> Self {
        let providers = summary.providers.iter();
        Self {
            sources: summary.providers.len(),
            unavailable: providers.filter(|provider| !provider.ok).count(),
        }
    }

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

#[cfg(test)]
mod tests {
    use super::super::results_input::fixtures::summary;
    use super::*;

    #[test]
    fn it_counts_the_sources_and_the_ones_that_did_not_answer() {
        for (answered, sources, unavailable, text) in [
            (&[true][..], 1, 0, "Searched 1 source"),
            (
                &[true, true, false][..],
                3,
                1,
                "Searched 3 sources · 1 unavailable",
            ),
        ] {
            let line = SourceLine::of(&summary(answered));
            assert_eq!(
                line,
                SourceLine {
                    sources,
                    unavailable
                }
            );
            assert_eq!(line.text(&Translator::default()), text);
        }
    }
}
