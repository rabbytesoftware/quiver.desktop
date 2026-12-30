use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use gpui::{App, Global};
use tokio::sync::watch;

#[derive(Clone, Default)]
pub struct TestWaker {
    waker: Arc<Mutex<Option<Waker>>>,
    rests: watch::Sender<u64>,
}

impl Global for TestWaker {}

impl TestWaker {
    pub fn of(cx: &mut App) -> Self {
        cx.default_global::<Self>().clone()
    }

    pub async fn learn(&self) {
        poll_fn(|cx| {
            *self.waker.lock().unwrap() = Some(cx.waker().clone());
            Poll::Ready(())
        })
        .await;
    }

    pub fn rests(&self) -> watch::Receiver<u64> {
        self.rests.subscribe()
    }

    pub(super) fn wake(&self) {
        self.rests.send_modify(|count| *count += 1);
        if let Some(waker) = self.waker.lock().unwrap().as_ref() {
            waker.wake_by_ref();
        }
    }
}
