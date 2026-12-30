use std::path::Path;
use std::sync::{Arc, Mutex};

use tokio::net::{UnixListener, UnixStream};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use super::asked::Asked;
use super::{Recorded, Routes};

pub struct FakeDaemon {
    pub requests: Arc<Mutex<Vec<Recorded>>>,
    seen: UnboundedReceiver<Recorded>,
    task: JoinHandle<()>,
}

impl Drop for FakeDaemon {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl FakeDaemon {
    pub fn bind(
        socket: &Path,
        routes: Routes,
    ) -> Self {
        let _ = std::fs::remove_file(socket);
        let listener = UnixListener::bind(socket).unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (tell, seen) = unbounded_channel();
        let task = tokio::spawn(accept(listener, routes, requests.clone(), tell));
        Self {
            requests,
            seen,
            task,
        }
    }

    pub async fn wait_for(
        &mut self,
        wanted: impl Fn(&Recorded) -> bool,
    ) -> Recorded {
        loop {
            let request = self.seen.recv().await.expect("daemon stopped");
            if wanted(&request) {
                return request;
            }
        }
    }

    pub fn paths(&self) -> Vec<(String, String)> {
        let requests = self.requests.lock().unwrap();
        let paths = requests.iter().map(|r| (r.method.clone(), r.path.clone()));
        paths.collect()
    }
}

async fn accept(
    listener: UnixListener,
    routes: Routes,
    requests: Arc<Mutex<Vec<Recorded>>>,
    tell: UnboundedSender<Recorded>,
) {
    while let Ok((stream, _)) = listener.accept().await {
        let (requests, tell) = (requests.clone(), tell.clone());
        tokio::spawn(serve(stream, routes.clone(), requests, tell));
    }
}

async fn serve(
    stream: UnixStream,
    routes: Routes,
    requests: Arc<Mutex<Vec<Recorded>>>,
    tell: UnboundedSender<Recorded>,
) {
    let Some(asked) = Asked::read_from(stream).await else {
        return;
    };
    let recorded = asked.recorded();
    requests.lock().unwrap().push(recorded.clone());
    let _ = tell.send(recorded.clone());
    asked.answer(routes(&recorded)).await;
}
