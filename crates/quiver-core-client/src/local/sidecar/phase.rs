use super::reply::Reply;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Starting,
    Answering,
    Closing,
}

impl Phase {
    pub fn asked_for_health(
        self,
        reply: Reply,
    ) -> Self {
        match (reply, self) {
            (Reply::Good, Self::Starting) => Self::Answering,
            (Reply::Refused, Self::Answering) => Self::Closing,
            _ => self,
        }
    }

    pub fn asked_to_stop(
        self,
        reply: Reply,
    ) -> Self {
        match (reply, self) {
            (Reply::Good, _) | (Reply::Refused, Self::Answering) => Self::Closing,
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Phase::{Answering, Closing, Starting};

    #[test]
    fn a_socket_that_refuses_means_closing_only_after_the_core_had_answered() {
        for (reply, health, stop) in [
            (
                Reply::Good,
                [Answering, Answering, Closing],
                [Closing, Closing, Closing],
            ),
            (
                Reply::Refused,
                [Starting, Closing, Closing],
                [Starting, Closing, Closing],
            ),
            (
                Reply::Silent,
                [Starting, Answering, Closing],
                [Starting, Answering, Closing],
            ),
            (
                Reply::Bad,
                [Starting, Answering, Closing],
                [Starting, Answering, Closing],
            ),
        ] {
            let phases = [Starting, Answering, Closing];
            let after_health = phases.map(|phase| phase.asked_for_health(reply));
            let after_stop = phases.map(|phase| phase.asked_to_stop(reply));
            assert_eq!((after_health, after_stop), (health, stop), "{reply:?}");
        }
    }
}
