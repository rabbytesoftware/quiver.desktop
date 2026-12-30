use std::io;
use std::sync::mpsc::{channel, Sender};
use std::thread::Builder;

use tokio::sync::oneshot;

pub(crate) type FileJob = Box<dyn FnOnce() + Send>;

const NAME: &str = "quiver-files";

#[derive(Clone)]
pub(super) struct FilesThread(Sender<FileJob>);

impl FilesThread {
    pub fn start() -> io::Result<Self> {
        let (jobs, inbox) = channel::<FileJob>();
        Builder::new()
            .name(NAME.to_owned())
            .spawn(move || inbox.into_iter().for_each(|job| job()))?;
        Ok(Self(jobs))
    }

    pub fn post(
        &self,
        job: impl FnOnce() + Send + 'static,
    ) -> Result<(), String> {
        self.0
            .send(Box::new(job))
            .map_err(|_| "the thread for files has ended".to_owned())
    }

    pub async fn has_done_what_was_posted(self) {
        let (done, waited) = oneshot::channel();
        let posted = self.post(move || {
            done.send(()).ok();
        });
        if let Err(error) = posted {
            return log::warn!("nobody waits for the files of the pages: {error}");
        }
        waited.await.ok();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, Receiver};

    use super::*;

    impl FilesThread {
        pub fn done_by_hand() -> (Self, Receiver<FileJob>) {
            let (jobs, inbox) = channel();
            (Self(jobs), inbox)
        }
    }

    #[tokio::test]
    async fn the_jobs_run_one_after_the_other_on_a_thread_of_their_own() {
        let files = FilesThread::start().unwrap();
        let (said, heard) = mpsc::channel();
        for number in 0..3 {
            let said = said.clone();
            files
                .post(move || {
                    let thread = std::thread::current().name().map(str::to_owned);
                    said.send((number, thread)).unwrap();
                })
                .unwrap();
        }
        files.has_done_what_was_posted().await;
        let on_it = |number| (number, Some(NAME.to_owned()));
        assert_eq!(heard.try_iter().collect::<Vec<_>>(), [0, 1, 2].map(on_it));
    }
}
