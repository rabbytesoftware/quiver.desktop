use crate::domain::LastReturn;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Click {
    pub newest_read: u64,
    pub known_run: Option<String>,
}

impl Click {
    pub fn is_after(
        &self,
        run: &LastReturn,
        read: u64,
    ) -> bool {
        let is_known = run.execution_id.is_some() && run.execution_id == self.known_run;
        is_known || read <= self.newest_read
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_is_older_when_it_was_known_or_its_read_was_asked_before() {
        let click = |known: Option<&str>| Click {
            newest_read: 2,
            known_run: known.map(Into::into),
        };
        for (run, known, read, is_older) in [
            (Some("a"), None, 2, true),
            (Some("a"), None, 3, false),
            (Some("a"), Some("a"), 3, true),
            (Some("a"), Some("b"), 3, false),
            (None, None, 3, false),
        ] {
            let last = LastReturn {
                execution_id: run.map(Into::into),
                ..LastReturn::default()
            };
            assert_eq!(
                click(known).is_after(&last, read),
                is_older,
                "{run:?} {known:?} {read}"
            );
        }
    }
}
