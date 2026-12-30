use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use super::PageThread;
use crate::services::arrow_windows::embedded::page_job::PageJob;

pub(in super::super) struct FakeThread(UnboundedSender<String>);

impl FakeThread {
    pub fn new() -> (Self, UnboundedReceiver<String>) {
        let (posted, jobs) = unbounded_channel();
        (Self(posted), jobs)
    }
}

impl PageThread for FakeThread {
    fn post(
        &self,
        job: PageJob,
    ) {
        self.0.send(name_of(&job)).ok();
    }
}

fn name_of(job: &PageJob) -> String {
    match job {
        PageJob::Open(work) => format!("open {}", work.id),
        PageJob::Tell(id, message) => format!("tell {id} {message:?}"),
        PageJob::Draw(id) => format!("draw {id}"),
        PageJob::Load(id, url) => format!("load {id} {url}"),
        PageJob::Destroy(id) => format!("destroy {id}"),
        PageJob::Wear(look) => format!("wear {look:?}"),
        PageJob::Rescale(_, scale) => format!("rescale {scale}"),
        PageJob::SaveTo(id, download, _) => format!("save {download} of {id}"),
        #[cfg(windows)]
        PageJob::AnswerDialog(id, given) => format!("answer {id} {given:?}"),
        PageJob::EndAll => "end all".to_owned(),
        #[cfg(target_os = "linux")]
        PageJob::Settle(_) => "settle".to_owned(),
    }
}
