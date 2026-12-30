use quiver_state::i18n::en::arrow_page::inspect as keys;
use quiver_state::i18n::Translator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    WhatItDoes,
    Manifest,
}

impl Tab {
    pub(super) const ALL: [Self; 2] = [Self::WhatItDoes, Self::Manifest];

    pub(super) fn id(self) -> &'static str {
        match self {
            Self::WhatItDoes => "arrow.inspect.what-it-does",
            Self::Manifest => "arrow.inspect.manifest",
        }
    }

    pub(super) fn label(
        self,
        tr: &Translator,
    ) -> String {
        match self {
            Self::WhatItDoes => tr.t(keys::WHAT_IT_DOES),
            Self::Manifest => tr.t(keys::MANIFEST),
        }
    }
}
