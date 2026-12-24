use super::because::because;
use crate::arrow_details::tries::Tried;
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

pub(super) struct Said {
    pub line: String,
    pub short: String,
}

impl Said {
    pub fn of_a_try(
        tried: &Tried,
        name: &str,
        tr: &Translator,
    ) -> Self {
        Self {
            line: tried.failed_line(name, tr),
            short: tried.short_line(tr),
        }
    }

    pub fn of_the_run(
        name: &str,
        tr: &Translator,
    ) -> Self {
        Self {
            line: tr.t_with(page::RUN_FAILED, &Params::new().with("name", name)),
            short: tr.t(page::RUN_FAILED_SHORT),
        }
    }

    pub fn because(
        self,
        reason: Option<&str>,
        tr: &Translator,
    ) -> Self {
        let with_reason = |line| because(line, reason.map(Into::into), tr);
        Self {
            line: with_reason(self.line),
            short: with_reason(self.short),
        }
    }
}
