use super::*;
use crate::console::state::BUFFER_CAP;

#[test]
fn versions_that_were_not_read_are_told_once_and_asked_for_again_ever_later() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    let mut waits = Vec::new();
    for asked in 1..=7 {
        assert_eq!(rig.versions_asked, asked);
        let epoch = rig.c.epoch;
        waits.extend(rig.c.on_versions(epoch, None));
        let fx = rig.c.timer_elapsed(TimerKind::Reading);
        rig.apply(fx);
    }
    let wanted = [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000];
    let wanted = wanted.map(|ms| ConsoleEffect::StartTimer {
        kind: TimerKind::Reading,
        ms,
    });
    assert_eq!(waits, wanted);
    assert_eq!(rig.texts(), ["VersionsUnavailable"]);
    rig.learn(supported());
    rig.open(true);
    assert_eq!(rig.sockets.len(), 1);
}

#[test]
fn a_core_that_is_away_is_not_asked_until_it_is_back() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    let epoch = rig.c.epoch;
    let fx = rig.c.on_versions(epoch, None);
    rig.apply(fx);
    assert_eq!(rig.timers, [TimerKind::Reading]);
    rig.sync("local", false);
    assert_eq!(rig.timers, []);
    rig.sync("local", true);
    assert_eq!(rig.versions_asked, 2);
}

#[test]
fn a_core_that_started_again_is_asked_for_its_versions_and_commands() {
    let mut rig = live();
    assert_eq!((rig.versions_asked, rig.commands_asked), (1, 1));
    rig.sync("local", false);
    rig.sync("local", true);
    rig.learn(supported());
    assert_eq!((rig.versions_asked, rig.commands_asked), (2, 2));
    rig.deliver(1, json!({"type": "ready", "seq": 1, "reset": true}));
    rig.learn(supported());
    assert_eq!((rig.versions_asked, rig.commands_asked), (3, 3));
}

#[test]
fn a_replay_that_never_ends_keeps_no_more_than_the_log_shows() {
    let mut rig = live();
    let last = BUFFER_CAP as u64 + 2;
    for seq in 1..=last {
        rig.deliver(0, log(seq, "line"));
    }
    let newest: Vec<LogFrame> = (3..=last)
        .map(|seq| parse_log_frame(&log(seq, "line")))
        .collect();
    assert_eq!(rig.c.replay, Some(newest));
}

#[test]
fn commands_that_were_not_read_are_told_once_and_asked_for_again() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    for asked in 1..=3 {
        let epoch = rig.c.epoch;
        let fx = rig.c.on_versions(epoch, Some(supported()));
        rig.apply(fx);
        assert_eq!(rig.commands_asked, asked);
        let fx = rig.c.on_commands(epoch, None, CommandsFor::Completion);
        let (kind, ms) = (TimerKind::Reading, 1000 << (asked - 1));
        assert_eq!(fx, [ConsoleEffect::StartTimer { kind, ms }]);
        let fx = rig.c.timer_elapsed(TimerKind::Reading);
        rig.apply(fx);
    }
    assert_eq!(rig.texts(), ["HelpUnavailable"]);
    rig.learn(supported());
    assert_eq!(rig.c.state.commands, table());
    assert_eq!(rig.c.reading_wait_ms, None);
}

#[test]
fn an_opened_console_asks_what_the_core_can_do_by_now() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    rig.learn(legacy());
    rig.open(true);
    rig.learn(supported());
    assert_eq!(rig.versions_asked, 2);
    assert_eq!(rig.sockets.len(), 1);
}
