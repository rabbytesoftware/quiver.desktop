use std::time::Duration;

use tokio::time::timeout;

use crate::transport::Transport;
use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::local::sidecar) enum Reply {
    Good,
    Bad,
    Refused,
    Busy,
    Silent,
}

impl Reply {
    pub async fn to(
        method: &str,
        path: &str,
        within: Duration,
        transport: &dyn Transport,
    ) -> Self {
        let asked = ::http::Request::builder()
            .method(method)
            .uri(format!("quiver://localhost{path}"))
            .body(Vec::new());
        let Ok(asked) = asked else {
            return Self::Bad;
        };
        match timeout(within, transport.request(asked)).await {
            Ok(Ok(answer)) if answer.status().is_success() => Self::Good,
            Ok(Ok(_)) => Self::Bad,
            Ok(Err(error)) => Self::of_error(&error),
            Err(_) => Self::Silent,
        }
    }

    pub fn of_error(error: &Error) -> Self {
        match error {
            Error::Connect(_) => Self::Refused,
            Error::Busy(_) => Self::Busy,
            _ => Self::Bad,
        }
    }

    pub fn unless_silent(
        self,
        before: Self,
    ) -> Self {
        match self {
            Self::Busy | Self::Silent => before,
            heard => heard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_socket_that_is_held_by_somebody_is_busy_and_not_refused() {
        for (error, reply) in [
            (Error::Connect("gone".into()), Reply::Refused),
            (Error::Busy("held".into()), Reply::Busy),
            (Error::Protocol("cut".into()), Reply::Bad),
        ] {
            assert_eq!(Reply::of_error(&error), reply, "{error:?}");
        }
    }

    #[test]
    fn silence_does_not_undo_what_was_heard_before() {
        assert_eq!(Reply::Silent.unless_silent(Reply::Bad), Reply::Bad);
        assert_eq!(Reply::Busy.unless_silent(Reply::Bad), Reply::Bad);
        assert_eq!(Reply::Good.unless_silent(Reply::Bad), Reply::Good);
        assert_eq!(Reply::Silent.unless_silent(Reply::Silent), Reply::Silent);
    }
}
