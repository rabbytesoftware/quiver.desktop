use tokio::runtime::Runtime;

pub(super) struct DemoRuntime(Option<Runtime>);

impl DemoRuntime {
    pub fn new() -> Self {
        Self(Some(Runtime::new().expect("runtime")))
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
    use std::future::pending;

    use tokio::sync::oneshot::channel;

    use super::*;

    #[test]
    fn what_runs_on_it_ends_with_its_owner() {
        let runtime = DemoRuntime::new();
        let (held, ended) = channel::<()>();
        runtime.get().spawn(async move {
            let _held = held;
            pending::<()>().await;
        });
        drop(runtime);
        assert!(ended.blocking_recv().is_err());
    }
}
