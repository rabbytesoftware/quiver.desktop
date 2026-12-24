use super::hearing::Reply;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Starting,
    Migrating,
    Serving,
    Closing,
}

impl Phase {
    pub fn after(
        self,
        reply: Reply,
    ) -> Self {
        match (self, reply) {
            (unchanged, Reply::Busy) => unchanged,
            (Self::Closing, _) | (Self::Migrating | Self::Serving, Reply::Refused) => Self::Closing,
            (Self::Starting, Reply::Refused) => Self::Starting,
            (Self::Starting | Self::Migrating, Reply::Silent) => Self::Migrating,
            (Self::Serving, Reply::Silent) | (_, Reply::Good | Reply::Bad) => Self::Serving,
        }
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
    use Phase::{Closing, Migrating, Serving, Starting};

    const EACH: [Phase; 4] = [Starting, Migrating, Serving, Closing];

    #[test]
    fn what_a_core_does_is_told_by_its_answers() {
        for (reply, after) in [
            (Reply::Good, [Serving, Serving, Serving, Closing]),
            (Reply::Bad, [Serving, Serving, Serving, Closing]),
            (Reply::Silent, [Migrating, Migrating, Serving, Closing]),
            (Reply::Busy, [Starting, Migrating, Serving, Closing]),
            (Reply::Refused, [Starting, Closing, Closing, Closing]),
        ] {
            assert_eq!(EACH.map(|phase| phase.after(reply)), after, "{reply:?}");
        }
    }

    #[test]
    fn only_a_silent_core_that_had_answered_hangs() {
        for reply in [Reply::Busy, Reply::Silent] {
            let hangs = EACH.map(|phase| phase.hangs_with(reply));
            assert_eq!(hangs, [false, false, true, false], "{reply:?}");
        }
        for reply in [Reply::Good, Reply::Bad, Reply::Refused] {
            assert!(!Serving.hangs_with(reply), "{reply:?}");
        }
    }
}
