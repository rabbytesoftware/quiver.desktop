use std::future::pending;
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(3);

pub(super) fn patience() -> Option<Duration> {
    cfg!(target_os = "macos").then_some(PATIENCE)
}

pub(super) async fn end_of(patience: Option<Duration>) {
    let Some(patience) = patience else {
        return pending().await;
    };
    tokio::time::sleep(patience).await;
}

#[cfg(test)]
mod tests {
    use std::future::Future as _;
    use std::pin::pin;
    use std::task::{Context, Waker};

    use super::*;

    #[test]
    fn only_macos_hides_a_page_so_only_there_the_wait_ends() {
        let wanted = match std::env::consts::OS {
            "macos" => Some(Duration::from_secs(3)),
            _ => None,
        };
        assert_eq!(patience(), wanted);
    }

    #[tokio::test]
    async fn a_wait_ends_and_no_patience_means_no_end() {
        end_of(Some(Duration::ZERO)).await;
        let mut endless = pin!(end_of(None));
        let mut nobody = Context::from_waker(Waker::noop());
        assert!(endless.as_mut().poll(&mut nobody).is_pending());
    }
}
