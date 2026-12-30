use std::future::pending;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ::http::{Request, Response};
use serde_json::json;
use tokio::sync::{watch, Notify};

use super::{Socket, StandIn};
use crate::local::sidecar::cores::{CoreProcess, StartsCore};
use crate::local::sidecar::SidecarManager;
use crate::local::StarterId;
use crate::transport::{Transport, WsStream};
use crate::Error;

const OK: u16 = 200;
const UNAVAILABLE: u16 = 503;
const DATA: &str = "its data is being prepared";
const FOLDER: &str = "another Core still uses this folder";

pub struct Computer {
    pub starter: StarterId,
    named: Mutex<Option<String>>,
    socket: Mutex<Socket>,
    opens: Mutex<Socket>,
    asked_to_stop: AtomicUsize,
    started: AtomicUsize,
    begun: Notify,
    asked: Notify,
    looks: watch::Sender<usize>,
    ours: Mutex<StandIn>,
}

#[async_trait::async_trait]
impl StartsCore for Computer {
    async fn start(&self) -> crate::Result<Box<dyn CoreProcess>> {
        self.started.fetch_add(1, Ordering::SeqCst);
        *self.ours.lock().unwrap() = StandIn::default();
        self.now(*self.opens.lock().unwrap());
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
        let is_a_request = asked.method() == "POST";
        if is_a_request {
            self.asked_to_stop.fetch_add(1, Ordering::SeqCst);
            self.asked.notify_one();
        } else {
            self.looks.send_modify(|looks| *looks += 1);
        }
        let socket = *self.socket.lock().unwrap();
        match socket {
            Socket::Answers => Ok(self.says(OK, "ok", "")),
            Socket::Starts if is_a_request => Ok(self.says(OK, "ok", "")),
            Socket::WaitsForFolder if is_a_request => Ok(self.says(OK, "ok", "")),
            Socket::Starts => Ok(self.says(UNAVAILABLE, "starting", DATA)),
            Socket::WaitsForFolder => Ok(self.says(UNAVAILABLE, "starting", FOLDER)),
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
            starter: StarterId::new(),
            named: Mutex::default(),
            socket: Mutex::new(Socket::Refuses),
            opens: Mutex::new(Socket::Answers),
            asked_to_stop: AtomicUsize::default(),
            started: AtomicUsize::default(),
            begun: Notify::new(),
            asked: Notify::new(),
            looks: watch::Sender::new(0),
            ours: Mutex::default(),
        }
    }

    pub fn that_takes_over(before: &StarterId) -> Self {
        Self {
            starter: StarterId::taken_over(&before.to_string()).unwrap(),
            ..Self::without_a_core()
        }
    }

    pub fn whose_core_starts_slowly() -> Self {
        Self::whose_core_starts_as(Socket::Refuses)
    }

    pub fn whose_core_starts_as(opens: Socket) -> Self {
        Self {
            opens: Mutex::new(opens),
            ..Self::without_a_core()
        }
    }

    pub fn next_starts_as(
        &self,
        opens: Socket,
    ) {
        *self.opens.lock().unwrap() = opens;
    }

    pub fn names(
        &self,
        id: impl ToString,
    ) {
        self.named.lock().unwrap().replace(id.to_string());
    }

    pub fn names_nobody(&self) {
        self.named.lock().unwrap().take();
    }

    fn says(
        &self,
        code: u16,
        status: &str,
        reason: &str,
    ) -> Response<Vec<u8>> {
        let named = self.named.lock().unwrap().clone();
        let said = json!({"status": status, "reason": reason, "started_by": named});
        let answer = Response::builder().status(code);
        answer.body(said.to_string().into_bytes()).unwrap()
    }

    pub async fn has_begun(&self) {
        self.begun.notified().await;
    }

    pub async fn is_looked_at(
        &self,
        times: usize,
    ) {
        let mut looks = self.looks.subscribe();
        let wanted = *looks.borrow() + times;
        looks.wait_for(|looks| *looks >= wanted).await.unwrap();
    }

    pub async fn is_asked_to_stop(&self) {
        self.asked.notified().await;
    }

    pub fn sidecar(self: &Arc<Self>) -> SidecarManager {
        SidecarManager::starting(self.clone(), self.clone(), self.starter.clone())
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
