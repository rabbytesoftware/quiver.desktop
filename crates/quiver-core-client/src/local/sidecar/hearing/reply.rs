use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::local::sidecar) enum Reply {
    Good,
    Starting,
    WaitsForFolder,
    Bad,
    Refused,
    Busy,
    Silent,
}

impl Reply {
    pub fn of_error(error: &Error) -> Self {
        match error {
            Error::Connect(_) => Self::Refused,
            Error::Busy(_) => Self::Busy,
            _ => Self::Bad,
        }
    }

    pub fn is_getting_ready(self) -> bool {
        matches!(self, Self::Starting | Self::WaitsForFolder)
    }

    pub fn is_from_somebody(self) -> bool {
        !matches!(self, Self::Refused | Self::Busy)
    }

    pub fn heard_or(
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
    fn nobody_there_does_not_undo_what_was_heard_before() {
        assert_eq!(Reply::Silent.heard_or(Reply::Bad), Reply::Bad);
        assert_eq!(Reply::Busy.heard_or(Reply::Bad), Reply::Bad);
        assert_eq!(Reply::Good.heard_or(Reply::Bad), Reply::Good);
        assert_eq!(Reply::Silent.heard_or(Reply::Silent), Reply::Silent);
    }
}
