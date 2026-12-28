use super::because::because;
use super::failed_work::FailedWork;
use crate::i18n::{Params, Translator};

pub(super) struct Said {
    pub line: String,
    pub short: String,
}

impl Said {
    pub fn of(
        failed: FailedWork<'_>,
        name: &str,
        tr: &Translator,
    ) -> Self {
        let (line, short) = failed.lines();
        let named = Params::new()
            .with("method", failed.method())
            .with("name", name);
        Self {
            line: tr.t_with(line, &named),
            short: tr.t_with(short, &named),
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
