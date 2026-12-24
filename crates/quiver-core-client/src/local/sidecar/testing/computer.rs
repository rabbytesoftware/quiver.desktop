use std::future::pending;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ::http::{Request, Response};
use tokio::sync::Notify;

use super::{Socket, StandIn};
use crate::local::sidecar::core_process::CoreProcess;
use crate::local::sidecar::starts_core::StartsCore;
use crate::local::sidecar::SidecarManager;
use crate::transport::{Transport, WsStream};
use crate::Error;

pub struct Computer {
    socket: Mutex<Socket>,
    opens: Socket,
    asked_to_stop: AtomicUsize,
    started: AtomicUsize,
    begun: Notify,
    asked: Notify,
    ours: Mutex<StandIn>,
}

impl StartsCore for Computer {
    fn start(&self) -> crate::Result<Box<dyn CoreProcess>> {
        self.started.fetch_add(1, Ordering::SeqCst);
        *self.ours.lock().unwrap() = StandIn::default();
        self.now(self.opens);
        self.begun.notify_one();
        Ok(Box::new(self.ours()))
    }
}

#[async_trait::async_trait]
impl Transport for Computer {
    async fn request(
        &self,
        asked: Request<Vec<u8>>,
    ) -> crate::Result<Response<Vec<u8>>> {
        if asked.method() == "POST" {
            self.asked_to_stop.fetch_add(1, Ordering::SeqCst);
            self.asked.notify_one();
        }
        let socket = *self.socket.lock().unwrap();
        match socket {
            Socket::Answers => Ok(Response::new(Vec::new())),
            Socket::Refuses => Err(Error::Connect("refused".into())),
            Socket::Busy => Err(Error::Busy("held".into())),
            Socket::Silent => pending().await,
        }
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> crate::Result<WsStream> {
        unreachable!("a sidecar opens no stream")
    }
}

impl Computer {
    pub fn without_a_core() -> Self {
        Self {
            socket: Mutex::new(Socket::Refuses),
            opens: Socket::Answers,
            asked_to_stop: AtomicUsize::default(),
            started: AtomicUsize::default(),
            begun: Notify::new(),
            asked: Notify::new(),
            ours: Mutex::default(),
        }
    }

    pub fn whose_core_starts_slowly() -> Self {
        Self {
            opens: Socket::Refuses,
            ..Self::without_a_core()
        }
    }

    pub async fn has_begun(&self) {
        self.begun.notified().await;
    }

    pub async fn is_asked_to_stop(&self) {
        self.asked.notified().await;
    }

    pub fn sidecar(self: &Arc<Self>) -> SidecarManager {
        SidecarManager::starting(self.clone(), self.clone())
    }

    pub fn now(
        &self,
        socket: Socket,
    ) {
        *self.socket.lock().unwrap() = socket;
    }

    pub fn ours(&self) -> StandIn {
        self.ours.lock().unwrap().clone()
    }

    pub fn ours_ends(&self) {
        self.ours().end();
    }

    pub fn counted(&self) -> [usize; 2] {
        [&self.started, &self.asked_to_stop].map(|count| count.load(Ordering::SeqCst))
    }
}
