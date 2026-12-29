use super::switching::may_go_on;
use super::Attempt;
use crate::domain::DownloadVerb;
use crate::downloads::StartUnderWay;
use crate::queries::arrow::fetch_dependencies;
use crate::queries::mutations::Variables;
use crate::Result;

impl Attempt<'_> {
    async fn tell_what_it_needs(&self) -> Vec<String> {
        let (host, row) = (&self.request.host, &self.request.namespace);
        match fetch_dependencies(self.api.as_ref(), row).await {
            Ok(needs) => {
                let needs: Vec<String> = needs.into_iter().map(|need| need.namespace).collect();
                let start = StartUnderWay {
                    verb: DownloadVerb::Install,
                    needs: needs.clone(),
                };
                self.starts.downloads.begin_start(host, row, start);
                needs
            }
            Err(err) => {
                let reason = err.without_what_core_said();
                log::warn!("{row}: what it needs could not be read: {reason}");
                Vec::new()
            }
        }
    }

    pub(super) async fn install(
        &self,
        variables: &Variables,
    ) -> Result<()> {
        let (host, row) = (&self.request.host, &self.request.namespace);
        let downloads = &self.starts.downloads;
        let ended_before = downloads.read(host, |all| all.under_way.ended_runs());
        let sent = self.mutations.install(row, variables);
        let (answer, needs) = tokio::join!(sent, self.tell_what_it_needs());
        if !answer.as_ref().is_err_and(may_go_on) {
            downloads.end_start(host, row);
        }
        match answer {
            Err(refusal) if refusal.is_answered() => {
                Err(self.named_by_its_need(refusal, &needs, &ended_before).await)
            }
            answer => answer,
        }
    }
}
