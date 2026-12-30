use std::future::Future;
use std::sync::Arc;

use quiver_arrow_host::{HostToWindow, WindowToHost};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use super::page::PageWork;
use super::page_guard::PageGuard;
use super::page_job::PageJob;
use super::thread::PageThread;
use crate::services::arrow_windows::PageChannels;

pub(super) fn launch(
    work: PageWork,
    from_page: UnboundedReceiver<WindowToHost>,
    patience: impl Future<Output = ()> + Send + 'static,
) -> PageChannels {
    let (id, thread) = (work.id, work.thread.clone());
    thread.post(PageJob::Open(Box::new(work)));
    let (to_page, commands) = unbounded_channel();
    let waiting = thread.clone();
    let tasks = [
        tokio::spawn(async move {
            patience.await;
            waiting.post(PageJob::Draw(id));
        }),
        tokio::spawn(relay(thread.clone(), id, commands)),
    ];
    PageChannels {
        to_page,
        from_page,
        guard: Box::new(PageGuard { thread, id, tasks }),
    }
}

async fn relay(
    thread: Arc<dyn PageThread>,
    id: u64,
    mut commands: UnboundedReceiver<HostToWindow>,
) {
    while let Some(command) = commands.recv().await {
        thread.post(PageJob::Tell(id, command));
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use quiver_platform::PageSpeaker;
    use tokio::sync::oneshot;

    use super::*;
    use crate::services::arrow_windows::embedded::files_thread::FilesThread;
    use crate::services::arrow_windows::embedded::parent::ParentHandle;
    use crate::services::arrow_windows::embedded::thread::FakeThread;

    fn launched(
        patience: impl Future<Output = ()> + Send + 'static
    ) -> (PageChannels, UnboundedReceiver<String>) {
        let (events, from_page) = unbounded_channel();
        let (thread, jobs) = FakeThread::new();
        let work = PageWork {
            id: 7,
            url: "arrow-app://ab.localhost/".to_owned(),
            parent: ParentHandle::nowhere(),
            speaker: PageSpeaker::default(),
            places: Default::default(),
            files: FilesThread::start().unwrap(),
            events,
            asks: unbounded_channel().0,
            thread: Arc::new(thread),
        };
        (launch(work, from_page, patience), jobs)
    }

    #[tokio::test]
    async fn commands_reach_the_page_s_thread_after_the_page_and_in_order() {
        let (link, mut jobs) = launched(pending());
        link.to_page.send(HostToWindow::Focus).unwrap();
        link.to_page.send(HostToWindow::Reload).unwrap();
        for wanted in ["open 7", "tell 7 Focus", "tell 7 Reload"] {
            assert_eq!(jobs.recv().await.as_deref(), Some(wanted));
        }
    }

    #[tokio::test]
    async fn a_page_that_never_finishes_is_shown_when_the_wait_ends() {
        let (end, ended) = oneshot::channel::<()>();
        let (link, mut jobs) = launched(async move {
            ended.await.ok();
        });
        assert_eq!(jobs.recv().await.as_deref(), Some("open 7"));
        link.to_page.send(HostToWindow::Reload).unwrap();
        assert_eq!(jobs.recv().await.as_deref(), Some("tell 7 Reload"));
        end.send(()).unwrap();
        assert_eq!(jobs.recv().await.as_deref(), Some("draw 7"));
    }

    #[tokio::test]
    async fn letting_go_of_a_page_destroys_it_and_ends_its_tasks() {
        let (link, mut jobs) = launched(pending());
        assert_eq!(jobs.recv().await.as_deref(), Some("open 7"));
        drop(link.guard);
        assert_eq!(jobs.recv().await.as_deref(), Some("destroy 7"));
        link.to_page.closed().await;
        assert_eq!(jobs.recv().await, None);
    }
}
