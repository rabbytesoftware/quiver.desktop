use tokio::runtime::{Builder, Runtime};

use super::test_waker::TestWaker;

pub(super) struct DemoRuntime(Option<Runtime>);

impl DemoRuntime {
    pub fn new(
        mut builder: Builder,
        waker: TestWaker,
    ) -> Self {
        let runtime = builder
            .enable_all()
            .on_thread_park(move || waker.wake())
            .build();
        Self(Some(runtime.expect("runtime")))
    }

    pub fn get(&self) -> &Runtime {
        self.0.as_ref().expect("a runtime until the drop")
    }
}

impl Drop for DemoRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            runtime.shutdown_background();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::{pending, poll_fn};
    use std::task::Poll;

    use tokio::sync::oneshot::channel;

    use super::*;

    #[test]
    fn what_runs_on_it_ends_with_its_owner() {
        let runtime = DemoRuntime::new(Builder::new_multi_thread(), TestWaker::default());
        let (held, ended) = channel::<()>();
        runtime.get().spawn(async move {
            let _held = held;
            pending::<()>().await;
        });
        drop(runtime);
        assert!(ended.blocking_recv().is_err());
    }

    #[tokio::test]
    async fn a_test_that_waits_is_woken_when_a_worker_goes_to_rest() {
        let waker = TestWaker::default();
        let runtime = DemoRuntime::new(Builder::new_multi_thread(), waker.clone());
        let mut has_waited = false;
        let woken = poll_fn(|_| {
            if has_waited {
                return Poll::Ready(());
            }
            has_waited = true;
            runtime.get().spawn(async {});
            Poll::Pending
        });
        waker.learn().await;
        woken.await;
    }
}
