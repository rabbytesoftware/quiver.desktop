use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::AbortHandle;

use super::exec::run_exec;
use crate::console::FrameSink;
use crate::transport::Transport;

#[derive(Default)]
pub struct ConsoleExecManager {
    runs: Arc<Mutex<HashMap<String, AbortHandle>>>,
}

impl ConsoleExecManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start<S: FrameSink>(
        &self,
        exec_id: String,
        transport: Arc<dyn Transport>,
        line: String,
        sink: S,
        deadline: Duration,
    ) -> tokio::task::JoinHandle<()> {
        let runs = Arc::clone(&self.runs);
        let id = exec_id.clone();
        let (registered, wait) = tokio::sync::oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            let _ = wait.await;
            run_exec(transport.as_ref(), &line, &sink, deadline).await;
            runs.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
        });
        self.register(exec_id, task.abort_handle());
        let _ = registered.send(());
        task
    }

    pub(super) fn register(
        &self,
        exec_id: String,
        handle: AbortHandle,
    ) {
        if let Some(previous) = self
            .runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(exec_id, handle)
        {
            previous.abort();
        }
    }

    pub fn cancel(
        &self,
        exec_id: &str,
    ) {
        if let Some(handle) = self
            .runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(exec_id)
        {
            handle.abort();
        }
    }

    pub fn cancel_all(&self) {
        for (_, handle) in self.runs.lock().unwrap_or_else(|e| e.into_inner()).drain() {
            handle.abort();
        }
    }

    #[cfg(test)]
    pub(super) fn in_flight(&self) -> usize {
        self.runs.lock().unwrap_or_else(|e| e.into_inner()).len()
    }
}
