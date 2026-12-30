use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use futures_util::lock::{Mutex, MutexGuard};
use gpui::http_client::{AsyncBody, FakeHttpClient, Response};
use gpui::TestAppContext;

const NOT_FOUND: u16 = 404;

#[derive(Clone)]
pub struct IconHost {
    asked: Arc<AtomicUsize>,
    door: Arc<Mutex<()>>,
}

impl IconHost {
    pub fn install(cx: &mut TestAppContext) -> Self {
        let host = Self {
            asked: Arc::default(),
            door: Arc::default(),
        };
        let serving = host.clone();
        let client = FakeHttpClient::create(move |request| {
            let host = serving.clone();
            host.asked.fetch_add(1, Ordering::SeqCst);
            async move {
                drop(host.door.lock().await);
                answer(&request.uri().to_string())
            }
        });
        cx.update(|cx| cx.set_http_client(client));
        host
    }

    pub fn shut(&self) -> MutexGuard<'_, ()> {
        self.door.try_lock().expect("nobody is at the door")
    }

    pub fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

fn answer(asked: &str) -> gpui::http_client::Result<Response<AsyncBody>> {
    let ink = asked.rsplit('/').next().unwrap_or_default();
    if ink == "missing" {
        let refused = Response::builder().status(NOT_FOUND);
        return Ok(refused.body(AsyncBody::empty())?);
    }
    let picture = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#{ink}"/></svg>"##
    );
    Ok(Response::new(AsyncBody::from(picture)))
}
