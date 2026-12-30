use super::Reply;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::local::sidecar) enum Phase {
    #[default]
    Starting,
    Migrating,
    Preparing,
    WaitingForFolder,
    Serving,
    Closing,
    TurnedAway,
}

impl Phase {
    pub fn after(
        self,
        reply: Reply,
    ) -> Self {
        match (self, reply) {
            (Self::Closing | Self::TurnedAway, _) | (_, Reply::Busy) => self,
            (_, Reply::Starting) => Self::Preparing,
            (_, Reply::WaitsForFolder) => Self::WaitingForFolder,
            (_, Reply::Good) => Self::Serving,
            (Self::Preparing | Self::WaitingForFolder, Reply::Bad | Reply::Silent) => self,
            (Self::Starting | Self::Migrating, Reply::Silent) => Self::Migrating,
            (_, Reply::Bad | Reply::Silent) => Self::Serving,
            (Self::Starting, Reply::Refused) => Self::Starting,
            (Self::WaitingForFolder, Reply::Refused) => Self::TurnedAway,
            (_, Reply::Refused) => Self::Closing,
        }
    }

    pub fn after_another_took_the_socket(self) -> Self {
        match self {
            Self::Starting | Self::WaitingForFolder | Self::TurnedAway => Self::TurnedAway,
            Self::Migrating | Self::Preparing | Self::Serving | Self::Closing => Self::Closing,
        }
    }

    pub fn is_getting_ready(self) -> bool {
        matches!(self, Self::Preparing | Self::WaitingForFolder)
    }

    pub fn is_over(self) -> bool {
        matches!(self, Self::Closing | Self::TurnedAway)
    }

    pub fn hangs_with(
        self,
        reply: Reply,
    ) -> bool {
        self == Self::Serving && matches!(reply, Reply::Busy | Reply::Silent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Phase::{
        Closing, Migrating, Preparing, Serving, Starting, TurnedAway, WaitingForFolder as Waiting,
    };

    const EACH: [Phase; 7] = [
        Starting, Migrating, Preparing, Waiting, Serving, Closing, TurnedAway,
    ];

    #[test]
    fn what_a_core_does_is_told_by_its_answers() {
        for (reply, [starting, migrating, preparing, waiting, serving]) in [
            (Reply::Good, [Serving; 5]),
            (Reply::Starting, [Preparing; 5]),
            (Reply::WaitsForFolder, [Waiting; 5]),
            (Reply::Bad, [Serving, Serving, Preparing, Waiting, Serving]),
            (
                Reply::Silent,
                [Migrating, Migrating, Preparing, Waiting, Serving],
            ),
            (
                Reply::Busy,
                [Starting, Migrating, Preparing, Waiting, Serving],
            ),
            (
                Reply::Refused,
                [Starting, Closing, Closing, TurnedAway, Closing],
            ),
        ] {
            let after = [
                starting, migrating, preparing, waiting, serving, Closing, TurnedAway,
            ];
            assert_eq!(EACH.map(|phase| phase.after(reply)), after, "{reply:?}");
        }
    }

    #[test]
    fn a_core_without_its_socket_closes_or_was_turned_away() {
        let after = EACH.map(Phase::after_another_took_the_socket);
        let wanted = [
            TurnedAway, Closing, Closing, TurnedAway, Closing, Closing, TurnedAway,
        ];
        assert_eq!(after, wanted);
    }

    #[test]
    fn only_a_silent_core_that_had_answered_hangs() {
        for reply in [Reply::Busy, Reply::Silent] {
            let hanging = EACH.into_iter().filter(|phase| phase.hangs_with(reply));
            assert_eq!(hanging.collect::<Vec<_>>(), [Serving], "{reply:?}");
        }
        for reply in [Reply::Good, Reply::Starting, Reply::Bad, Reply::Refused] {
            assert!(!Serving.hangs_with(reply), "{reply:?}");
        }
    }
}
