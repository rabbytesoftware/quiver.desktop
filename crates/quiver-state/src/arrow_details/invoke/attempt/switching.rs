use super::Attempt;
use crate::namespace::with_selector;
use crate::queries::mutations::Variables;
use crate::{Error, Result};

pub(super) fn may_go_on(refusal: &Error) -> bool {
    matches!(refusal, Error::Api(answer) if answer.is_unanswered)
}

fn name_after<'a>(
    refusal: &'a Error,
    from: &str,
) -> Option<&'a str> {
    let Error::Api(answer) = refusal else {
        return None;
    };
    answer.namespace.as_deref().filter(|row| *row != from)
}

impl Attempt<'_> {
    fn note_switch(
        &self,
        to: &str,
    ) -> Result<()> {
        let (host, from) = (&self.request.host, &self.request.namespace);
        let row = with_selector(from, to);
        if row == *from {
            return Ok(());
        }
        self.starts.saved.begin_switch(host, from, &row)?;
        self.starts.downloads.begin_switch(host, &row);
        Ok(())
    }

    pub(super) async fn switch(
        &self,
        to: &str,
        variables: &Variables,
    ) -> Result<()> {
        let (host, from) = (&self.request.host, &self.request.namespace);
        let saved = &self.starts.saved;
        self.note_switch(to)?;
        match self.mutations.switch(from, to, variables).await {
            Ok(row) => saved.switch_goes_to(host, from, &row),
            Err(err) if may_go_on(&err) => {
                saved.switch_goes_on(host, from);
                Err(err)
            }
            Err(err) => {
                match name_after(&err, from) {
                    Some(row) => saved.switch_goes_to(host, from, row)?,
                    None => saved.switch_was_refused(host, from),
                }
                let downloads = &self.starts.downloads;
                downloads.end_switch(host, &with_selector(from, to));
                Err(err)
            }
        }
    }
}
