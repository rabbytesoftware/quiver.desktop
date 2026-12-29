use super::switching::may_go_on;
use super::Attempt;
use crate::domain::DownloadVerb;
use crate::downloads::StartUnderWay;
use crate::queries::arrow::fetch_dependencies;
use crate::queries::mutations::Variables;
use crate::Result;

impl Attempt<'_> {
    async fn tell_what_it_needs(&self) {
        let (host, row) = (&self.request.host, &self.request.namespace);
        match fetch_dependencies(self.api.as_ref(), row).await {
            Ok(needs) => {
                let start = StartUnderWay {
                    verb: DownloadVerb::Install,
                    needs: needs.into_iter().map(|need| need.namespace).collect(),
                };
                self.starts.downloads.begin_start(host, row, start);
            }
            Err(err) => {
                let reason = err.without_what_core_said();
                log::warn!("{row}: what it needs could not be read: {reason}");
            }
        }
    }

    pub(super) async fn install(
        &self,
        variables: &Variables,
    ) -> Result<()> {
        let (host, row) = (&self.request.host, &self.request.namespace);
        let sent = self.mutations.install(row, variables);
        let (answer, ()) = tokio::join!(sent, self.tell_what_it_needs());
        if !answer.as_ref().is_err_and(may_go_on) {
            self.starts.downloads.end_start(host, row);
        }
        answer
    }
}
