use std::collections::BTreeSet;

use super::Attempt;
use crate::arrow_details::run_failure::{error_of, has_failed_program};
use crate::domain::{LastReturn, Outcome, RuntimeUpdate};
use crate::namespace::is_row_of;
use crate::queries::output::fetch_last_printed;
use crate::queries::runtimes::fetch_runtimes;
use crate::{Error, Result};

const INSTALL_RUN: &str = "_install";

pub(super) struct FailedNeed {
    row: String,
    last: LastReturn,
}

impl FailedNeed {
    fn in_runtime(
        runtime: RuntimeUpdate,
        ended_before: &BTreeSet<String>,
    ) -> Option<Self> {
        let last = runtime.last_return?;
        let is_new = !ended_before.contains(last.execution_id.as_ref()?);
        let has_failed = last.outcome == Outcome::Failed && last.method == INSTALL_RUN;
        (is_new && has_failed).then_some(Self {
            row: runtime.namespace,
            last,
        })
    }
}

impl Attempt<'_> {
    async fn find_failed_need(
        &self,
        needs: &[String],
        ended_before: &BTreeSet<String>,
    ) -> Result<Option<FailedNeed>> {
        if needs.is_empty() {
            return Ok(None);
        }
        let runtimes = fetch_runtimes(self.api.as_ref()).await?.into_iter();
        let mut needed = runtimes.filter(|it| {
            let mut needs = needs.iter();
            needs.any(|need| is_row_of(&it.namespace, need))
        });
        Ok(needed.find_map(|it| FailedNeed::in_runtime(it, ended_before)))
    }

    async fn reason_of(
        &self,
        need: &FailedNeed,
    ) -> Option<String> {
        let FailedNeed { row, last } = need;
        if !has_failed_program(last) {
            return error_of(last);
        }
        let printed = fetch_last_printed(self.api.as_ref(), row, last.method_name()).await;
        let printed = printed.unwrap_or_else(|err| {
            let reason = err.without_what_core_said();
            log::warn!("{row}: what its install printed could not be read: {reason}");
            None
        });
        printed.or_else(|| error_of(last))
    }

    pub(super) async fn named_by_its_need(
        &self,
        refusal: Error,
        needs: &[String],
        ended_before: &BTreeSet<String>,
    ) -> Error {
        match self.find_failed_need(needs, ended_before).await {
            Ok(Some(need)) => Error::NeedNotInstalled {
                reason: self.reason_of(&need).await,
                namespace: need.row,
            },
            Ok(None) => refusal,
            Err(err) => {
                let row = &self.request.namespace;
                let reason = err.without_what_core_said();
                log::warn!("{row}: why it wasn't installed could not be read: {reason}");
                refusal
            }
        }
    }
}
