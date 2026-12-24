use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use gpui::{App, Global};

#[derive(Clone, Default)]
pub struct TestWaker(Arc<Mutex<Option<Waker>>>);

impl Global for TestWaker {}

impl TestWaker {
    pub fn of(cx: &mut App) -> Self {
        cx.default_global::<Self>().clone()
    }

    pub async fn learn(&self) {
        poll_fn(|cx| {
            *self.0.lock().unwrap() = Some(cx.waker().clone());
            Poll::Ready(())
        })
        .await;
    }

    pub(super) fn wake(&self) {
        if let Some(waker) = self.0.lock().unwrap().as_ref() {
            waker.wake_by_ref();
        }
    }
}
