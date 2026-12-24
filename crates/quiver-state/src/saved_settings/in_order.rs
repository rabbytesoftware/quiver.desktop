use std::sync::{Arc, OnceLock};

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

use super::SavedSettings;

type Work = Box<dyn FnOnce() + Send>;

pub(super) type WorkQueue = Arc<OnceLock<UnboundedSender<Work>>>;

async fn run(mut queue: UnboundedReceiver<Work>) {
    while let Some(work) = queue.recv().await {
        if let Err(err) = tokio::task::spawn_blocking(work).await {
            log::error!("saved settings: {err}");
        }
    }
}

fn start() -> UnboundedSender<Work> {
    let (add, queue) = unbounded_channel();
    tokio::spawn(run(queue));
    add
}

impl SavedSettings {
    pub fn in_order<R: Send + 'static>(
        &self,
        work: impl FnOnce(&Self) -> R + Send + 'static,
    ) -> oneshot::Receiver<R> {
        let (done, answer) = oneshot::channel();
        let saved = self.clone();
        let work = move || drop(done.send(work(&saved)));
        if self.queue.get_or_init(start).send(Box::new(work)).is_err() {
            log::error!("saved settings: nothing is saved any more, Quiver is closing");
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use crate::saved_settings::in_memory_settings;

    #[tokio::test]
    async fn work_runs_in_the_order_it_was_added_and_one_that_panics_stops_nothing() {
        let saved = in_memory_settings();
        let (go, wait) = mpsc::channel::<()>();
        let (tell, told) = mpsc::channel();
        let first = tell.clone();
        drop(saved.in_order(move |_| {
            wait.recv().unwrap();
            first.send(1).unwrap();
        }));
        let broken = saved.in_order(|_| panic!("a broken piece of work"));
        let last = saved.in_order(move |_| tell.send(2).unwrap());
        go.send(()).unwrap();
        last.await.unwrap();
        assert!(broken.await.is_err());
        assert_eq!(told.iter().collect::<Vec<_>>(), [1, 2]);
    }
}
