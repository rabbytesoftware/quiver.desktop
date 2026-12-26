mod log_stream;
mod stream_action;

pub use log_stream::LogStream;
pub use log_stream::RECONNECT_BASE_MS;
pub use log_stream::RECONNECT_MAX_MS;
pub use stream_action::StreamAction;

pub const LOGS_PATH: &str = "/v0/console/logs";

pub fn stream_path(cursor: Option<u64>) -> String {
    match cursor {
        Some(since) => format!("{LOGS_PATH}?level=debug&since={since}"),
        None => format!("{LOGS_PATH}?level=debug"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::entries::StreamState;
    use super::*;

    fn open_attempt(actions: &[StreamAction]) -> u64 {
        actions
            .iter()
            .find_map(|a| match a {
                StreamAction::Open { attempt, .. } => Some(*attempt),
                _ => None,
            })
            .expect("an Open action")
    }

    fn wait_ms(actions: &[StreamAction]) -> u64 {
        actions
            .iter()
            .find_map(|a| match a {
                StreamAction::Wait { ms } => Some(*ms),
                _ => None,
            })
            .expect("a Wait action")
    }

    #[test]
    fn the_path_asks_for_debug_and_resumes_after_the_cursor() {
        assert_eq!(stream_path(None), "/v0/console/logs?level=debug");
        assert_eq!(
            stream_path(Some(412)),
            "/v0/console/logs?level=debug&since=412"
        );
    }

    #[test]
    fn starting_connects_and_goes_live_on_open_and_start_twice_is_one_socket() {
        let mut s = LogStream::default();
        let started = s.start(None);
        assert_eq!(started[0], StreamAction::State(StreamState::Connecting));
        let attempt = open_attempt(&started);
        assert!(s.start(None).is_empty());
        assert_eq!(s.on_open(attempt), [StreamAction::State(StreamState::Live)]);
        assert!(s.running());
    }

    #[test]
    fn a_dropped_connection_reconnects_from_the_cursor_with_a_doubling_backoff_capped_at_thirty_seconds(
    ) {
        let mut s = LogStream::default();
        let mut attempt = open_attempt(&s.start(None));
        let mut waits = Vec::new();
        for _ in 0..7 {
            let dropped = s.on_close(attempt);
            assert_eq!(dropped[0], StreamAction::State(StreamState::Reconnecting));
            waits.push(wait_ms(&dropped));
            let again = s.on_timer(Some(9));
            assert!(
                matches!(&again[1], StreamAction::Open { path, .. } if path.ends_with("since=9"))
            );
            attempt = open_attempt(&again);
        }
        assert_eq!(waits, [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]);
    }

    #[test]
    fn a_successful_open_resets_the_backoff() {
        let mut s = LogStream::default();
        let a = open_attempt(&s.start(None));
        s.on_close(a);
        let b = open_attempt(&s.on_timer(None));
        s.on_close(b);
        let c = open_attempt(&s.on_timer(None));
        s.on_open(c);
        assert_eq!(wait_ms(&s.on_close(c)), RECONNECT_BASE_MS);
    }

    #[test]
    fn the_first_attempt_is_connecting_and_later_ones_are_reconnecting() {
        let mut s = LogStream::default();
        let a = open_attempt(&s.start(None));
        s.on_close(a);
        assert_eq!(
            s.on_timer(None)[0],
            StreamAction::State(StreamState::Reconnecting)
        );
    }

    #[test]
    fn stopping_closes_the_socket_silently_and_stale_events_are_ignored() {
        let mut s = LogStream::default();
        let a = open_attempt(&s.start(None));
        let stopped = s.stop();
        assert!(stopped.contains(&StreamAction::Close { attempt: a }));
        assert_eq!(
            stopped.last(),
            Some(&StreamAction::State(StreamState::Idle))
        );
        assert!(
            s.on_close(a).is_empty(),
            "the close we caused must not schedule a reconnect"
        );
        assert!(s.on_open(a).is_empty());
        assert!(!s.accepts(a));
        assert!(s.stop().is_empty());
        assert!(!s.running());
    }

    #[test]
    fn stopping_while_waiting_cancels_the_timer_and_a_late_timer_does_nothing() {
        let mut s = LogStream::default();
        let a = open_attempt(&s.start(None));
        s.on_close(a);
        assert!(s.stop().contains(&StreamAction::CancelWait));
        assert!(s.on_timer(None).is_empty());
    }

    #[test]
    fn a_new_attempt_makes_the_old_sockets_events_stale() {
        let mut s = LogStream::default();
        let a = open_attempt(&s.start(None));
        s.on_close(a);
        let b = open_attempt(&s.on_timer(None));
        assert!(!s.accepts(a) && s.accepts(b));
        assert!(s.on_close(a).is_empty());
    }
}
