use gpui::{Global, TestAppContext};
use tokio::runtime::{Builder, Runtime};
use tokio::sync::watch;

#[derive(Clone)]
pub struct WorkerRest(watch::Receiver<u64>);

impl Global for WorkerRest {}

impl WorkerRest {
    pub fn runtime(cx: &mut TestAppContext) -> &'static Runtime {
        let (rests, seen) = watch::channel(0);
        let runtime = Builder::new_multi_thread()
            .enable_all()
            .on_thread_park(move || rests.send_modify(|count| *count += 1))
            .build()
            .unwrap();
        cx.update(|cx| cx.set_global(Self(seen)));
        Box::leak(Box::new(runtime))
    }

    pub fn of(cx: &TestAppContext) -> Self {
        cx.read(|cx| cx.global::<Self>().clone())
    }

    pub fn forget(&mut self) {
        self.0.borrow_and_update();
    }

    pub async fn next(&mut self) {
        self.0.changed().await.unwrap();
    }
}
