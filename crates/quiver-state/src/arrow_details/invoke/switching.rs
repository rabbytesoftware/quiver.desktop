use super::attempt::Attempt;
use crate::namespace::with_selector;
use crate::queries::mutations::Variables;
use crate::{Error, Result};

fn may_go_on(refusal: &Error) -> bool {
    matches!(refusal, Error::Api(answer) if answer.is_unanswered)
}

impl Attempt<'_> {
    fn note_switch(
        &self,
        to: &str,
    ) -> Result<()> {
        let (host, from) = (&self.request.host, &self.request.namespace);
        let row = with_selector(from, to);
        match row == *from {
            true => Ok(()),
            false => self.starts.saved.begin_switch(host, from, &row),
        }
    }

    pub(super) async fn switch(
        &self,
        to: &str,
        variables: &Variables,
    ) -> Result<()> {
        let (host, from) = (&self.request.host, &self.request.namespace);
        let saved = &self.starts.saved;
        self.note_switch(to)?;
        match self.downloads.switch(from, to, variables).await {
            Ok(row) => saved.switch_goes_to(host, from, &row),
            Err(err) if may_go_on(&err) => {
                saved.switch_goes_on(host, from);
                Err(err)
            }
            Err(err) => {
                saved.switch_was_refused(host, from);
                Err(err)
            }
        }
    }
}
