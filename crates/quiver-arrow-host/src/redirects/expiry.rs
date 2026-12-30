use std::future::Future;

use tokio::task::JoinHandle;

pub(super) struct Expiry(JoinHandle<()>);

impl Expiry {
    pub fn by(end: impl Future<Output = ()> + Send + 'static) -> Self {
        Self(tokio::spawn(end))
    }

    #[cfg(test)]
    pub async fn ended(mut self) {
        (&mut self.0).await.unwrap();
    }
}

impl Drop for Expiry {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use tokio::sync::oneshot;

    use super::*;

    #[tokio::test]
    async fn an_expiry_nobody_needs_any_more_ends() {
        let (kept, ended) = oneshot::channel::<()>();
        let expiry = Expiry::by(async move {
            let _kept = kept;
            pending().await
        });
        drop(expiry);
        assert!(ended.await.is_err());
    }
}
