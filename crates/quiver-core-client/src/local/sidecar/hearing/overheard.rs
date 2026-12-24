use std::sync::Arc;
use std::time::Duration;

use ::http::{Request, Response, StatusCode};
use async_trait::async_trait;
use tokio::time::timeout;

use super::{Heard, KnownCore, Reply};
use crate::local::sidecar::cores::CoreSlot;
use crate::local::StarterId;
use crate::transport::{StreamResponse, Transport, WsStream};
use crate::Result;

const ANSWERS_WITHIN: Duration = Duration::from_secs(2);
const TAKES_WITHIN: Duration = Duration::from_secs(3);

pub(in crate::local::sidecar) struct Overheard {
    transport: Arc<dyn Transport>,
    cores: [CoreSlot; 2],
    starter: StarterId,
}

impl Overheard {
    pub fn by(
        cores: [CoreSlot; 2],
        transport: Arc<dyn Transport>,
        starter: StarterId,
    ) -> Self {
        Self {
            transport,
            cores,
            starter,
        }
    }

    pub async fn health(&self) -> Heard {
        let asked = self.those_held();
        let answer = self.ask("GET", "/v0/health", ANSWERS_WITHIN).await;
        let heard = match answer {
            Ok(answer) => Heard::of_health(&answer, &self.starter),
            Err(reply) => Heard::from(reply),
        };
        tell(&asked, heard);
        heard
    }

    pub async fn request_shutdown(&self) -> Reply {
        let asked = self.those_held();
        let answer = self.ask("POST", "/v0/system/shutdown", TAKES_WITHIN).await;
        let reply = match answer {
            Ok(answer) if answer.status().is_success() => Reply::Good,
            Ok(_) => Reply::Bad,
            Err(reply) => reply,
        };
        if reply != Reply::Good {
            tell(&asked, Heard::from(reply));
        }
        reply
    }

    async fn ask(
        &self,
        method: &str,
        path: &str,
        within: Duration,
    ) -> std::result::Result<Response<Vec<u8>>, Reply> {
        let question = Request::builder()
            .method(method)
            .uri(format!("quiver://localhost{path}"))
            .body(Vec::new())
            .map_err(|_| Reply::Bad)?;
        match timeout(within, self.transport.request(question)).await {
            Ok(answer) => answer.map_err(|error| Reply::of_error(&error)),
            Err(_) => Err(Reply::Silent),
        }
    }

    fn those_held(&self) -> Vec<KnownCore> {
        let cores = self.cores.iter();
        cores.filter_map(CoreSlot::known).collect()
    }
}

fn tell(
    asked: &[KnownCore],
    heard: Heard,
) {
    asked.iter().for_each(|core| core.hear(heard));
}

fn reply_with(status: StatusCode) -> Reply {
    match status {
        StatusCode::SERVICE_UNAVAILABLE => Reply::Busy,
        _ => Reply::Good,
    }
}

#[async_trait]
impl Transport for Overheard {
    async fn request(
        &self,
        req: Request<Vec<u8>>,
    ) -> Result<Response<Vec<u8>>> {
        let asked = self.those_held();
        let answer = self.transport.request(req).await;
        let reply = answer
            .as_ref()
            .map_or_else(Reply::of_error, |answer| reply_with(answer.status()));
        tell(&asked, Heard::from(reply));
        answer
    }

    async fn open_ws(
        &self,
        path: &str,
    ) -> Result<WsStream> {
        let asked = self.those_held();
        let answer = self.transport.open_ws(path).await;
        let reply = answer
            .as_ref()
            .map_or_else(Reply::of_error, |_| Reply::Good);
        tell(&asked, Heard::from(reply));
        answer
    }

    async fn request_stream(
        &self,
        req: Request<Vec<u8>>,
        deadline: Duration,
    ) -> Result<StreamResponse> {
        let asked = self.those_held();
        let answer = self.transport.request_stream(req, deadline).await;
        let reply = answer.as_ref().map_or_else(Reply::of_error, |answer| {
            StatusCode::from_u16(answer.status).map_or(Reply::Bad, reply_with)
        });
        tell(&asked, Heard::from(reply));
        answer
    }
}

#[cfg(test)]
mod tests;
