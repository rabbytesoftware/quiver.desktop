use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use crate::upstream::{ArrowUpstream, WsRelay};
use crate::{ArrowRequest, ArrowResponse, Error, Result};

use super::ok;

pub(super) struct Site(Mutex<Vec<String>>);

impl Site {
    pub fn new() -> Arc<Self> {
        Arc::new(Self(Mutex::default()))
    }

    pub fn visited(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

#[async_trait]
impl ArrowUpstream for Site {
    async fn request(
        &self,
        req: ArrowRequest,
    ) -> Result<ArrowResponse> {
        let path = req
            .uri
            .strip_prefix("/v0/ui/github.com%2Fuser%2Fchat")
            .unwrap()
            .to_owned();
        self.0.lock().unwrap().push(path.clone());
        let (status, location) = match path.as_str() {
            "/form" => (307, "/sent"),
            "/sent" => {
                let body = String::from_utf8(req.body).unwrap();
                return Ok(ok(&format!("{} {body}", req.method), "text/plain"));
            }
            "/again" if req.method == "POST" => (303, "/again#saved"),
            "/" => (302, "/start"),
            "/start" => (302, "home"),
            "/round" => (302, "/round"),
            "/away" => (302, "https://example.com/"),
            "/climb" => (302, "/a/%2e%2e%5cb"),
            _ => return Ok(ok("home", "text/plain")),
        };
        let mut resp = ArrowResponse::new(status, Vec::new());
        resp.headers.set("location", location);
        Ok(resp)
    }

    async fn open_ws(
        &self,
        _: &str,
    ) -> Result<Box<dyn WsRelay>> {
        Err(Error::Upstream("not used".into()))
    }
}
