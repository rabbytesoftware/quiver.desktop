use super::{Heard, Phase, Reply, Starter};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Standing {
    pub phase: Phase,
    pub has_lost_its_socket: bool,
    has_named_us: bool,
}

impl Standing {
    pub fn hear(
        &mut self,
        heard: Heard,
    ) {
        if self.is_from_another(heard) {
            self.has_lost_its_socket = true;
            self.phase = self.phase.after_another_took_the_socket();
            return;
        }
        let had_a_socket = self.phase != Phase::Starting;
        self.has_named_us |= heard.starter == Starter::Ours;
        self.has_lost_its_socket |= had_a_socket && heard.reply == Reply::Refused;
        self.phase = self.phase.after(heard.reply);
    }

    fn is_from_another(
        &self,
        heard: Heard,
    ) -> bool {
        let would_name_us = self.has_named_us || heard.reply.is_getting_ready();
        match heard.starter {
            Starter::SomebodyElse => true,
            Starter::Unnamed => would_name_us,
            Starter::Ours | Starter::Unknown => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(heard: &[(Reply, Starter)]) -> (Phase, bool) {
        let mut standing = Standing::default();
        for (reply, starter) in heard.iter().copied() {
            standing.hear(Heard { reply, starter });
        }
        (standing.phase, standing.has_lost_its_socket)
    }

    #[test]
    fn an_answer_of_another_core_is_never_taken_for_ours() {
        use Reply::{Good, Refused, Starting};
        use Starter::{Ours, SomebodyElse, Unknown, Unnamed};
        for (heard, wanted) in [
            (vec![(Good, Unnamed)], (Phase::Serving, false)),
            (vec![(Good, Ours)], (Phase::Serving, false)),
            (vec![(Good, SomebodyElse)], (Phase::TurnedAway, true)),
            (vec![(Starting, Unnamed)], (Phase::TurnedAway, true)),
            (vec![(Good, Ours), (Good, Unnamed)], (Phase::Closing, true)),
            (vec![(Good, Ours), (Good, Unknown)], (Phase::Serving, false)),
            (vec![(Refused, Unknown)], (Phase::Starting, false)),
            (
                vec![(Good, Ours), (Refused, Unknown)],
                (Phase::Closing, true),
            ),
        ] {
            assert_eq!(after(&heard), wanted, "{heard:?}");
        }
    }
}
