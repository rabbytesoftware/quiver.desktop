use std::pin::pin;

use futures_util::future::FutureExt;
use tokio::time::{timeout_at, Instant};

use super::attempt::Attempt;
use crate::arrow_details::banner::Action;
use crate::domain::ArrowDetail;
use crate::queries::mutations::Variables;
use crate::{Error, Result};

pub(super) struct RunValues {
    pub(super) variables: Variables,
    pub(super) missing_until: Option<Instant>,
}

impl RunValues {
    fn complete(variables: Variables) -> Self {
        Self {
            variables,
            missing_until: None,
        }
    }
}

impl Attempt<'_> {
    async fn is_replaced(&self) {
        let mut replaced = self.replaced.clone();
        while replaced.changed().await.is_ok() {}
    }

    pub(super) async fn all_values(
        &self,
        detail: &ArrowDetail,
        until: Instant,
    ) -> Result<Variables> {
        let namespace = detail.namespace.clone();
        let saved = &self.starts.saved;
        let answer = saved.values_for_run(&self.request.host, &detail.namespace, &detail.variables);
        let mut answer = pin!(answer);
        if let Some(known) = answer.as_mut().now_or_never() {
            return known;
        }
        tokio::select! {
            biased;
            () = self.is_replaced() => Err(Error::Replaced { namespace }),
            answer = timeout_at(until, answer) => {
                answer.unwrap_or(Err(Error::KeychainSilent { namespace }))
            }
        }
    }

    async fn values_to_restart(
        &self,
        detail: &ArrowDetail,
        soon: Instant,
        latest: Instant,
    ) -> Result<RunValues> {
        let answer = self.all_values(detail, soon).await;
        if !matches!(answer, Err(Error::KeychainSilent { .. })) {
            return answer.map(RunValues::complete);
        }
        let host = &self.request.host;
        Ok(RunValues {
            variables: self.starts.values_to_end(host, detail, soon).await,
            missing_until: Some(latest),
        })
    }

    pub(super) async fn values(
        &self,
        detail: &ArrowDetail,
    ) -> Result<RunValues> {
        let (now, limits) = (Instant::now(), self.starts.limits);
        let (soon, latest) = (now + limits.to_end, now + limits.to_run);
        let host = &self.request.host;
        let variables = match self.request.action {
            Action::Restart => return self.values_to_restart(detail, soon, latest).await,
            Action::AddToLibrary => Variables::new(),
            Action::Stop => self.starts.values_to_end(host, detail, soon).await,
            _ => self.all_values(detail, latest).await?,
        };
        Ok(RunValues::complete(variables))
    }
}
