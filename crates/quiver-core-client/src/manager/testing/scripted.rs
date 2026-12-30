use std::collections::VecDeque;
use std::sync::Mutex;

use async_trait::async_trait;
use http::{Request, Response};
use tokio::sync::Notify;

use crate::transport::{Transport, WsStream};
use crate::{Error, Result};

pub(in crate::manager) struct Scripted {
    answers: Mutex<VecDeque<bool>>,
    pub asked: Notify,
}

impl Scripted {
    pub fn answering(answers: &[bool]) -> Self {
        Self {
            answers: Mutex::new(answers.iter().copied().collect()),
            asked: Notify::new(),
        }
    }

    pub fn left(&self) -> usize {
        self.answers.lock().unwrap().len()
    }
}

fn gone() -> Error {
    Error::Connect("gone".into())
}

#[async_trait]
impl Transport for Scripted {
    async fn request(
        &self,
        _req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        let is_up = self.answers.lock().unwrap().pop_front();
        self.asked.notify_one();
        match is_up.expect("nobody asks more often than the test says") {
            true => Ok(Response::new(Vec::new())),
            false => Err(gone()),
        }
    }

    async fn open_ws(
        &self,
        _path: &str,
    ) -> Result<WsStream> {
        Err(gone())
    }
}
