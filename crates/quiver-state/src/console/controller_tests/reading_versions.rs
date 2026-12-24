use super::*;
use crate::console::state::BUFFER_CAP;

fn asking() -> Rig {
    let mut rig = Rig::default();
    rig.open(true);
    rig.sync("local", true);
    rig
}

fn again_after(ms: u64) -> Vec<ConsoleEffect> {
    let kind = TimerKind::Reading;
    vec![ConsoleEffect::StartTimer { kind, ms }]
}

fn ask_again(rig: &mut Rig) {
    let fx = rig.c.timer_elapsed(TimerKind::Reading);
    rig.apply(fx);
}

#[test]
fn versions_that_were_not_read_are_told_once_and_asked_for_again_ever_later() {
    let mut rig = asking();
    for ms in [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000] {
        assert_eq!(rig.c.on_versions(rig.read, None), again_after(ms));
        ask_again(&mut rig);
    }
    assert_eq!(rig.versions_asked, 8);
    assert_eq!(rig.texts(), ["VersionsUnavailable"]);
    rig.learn(supported());
    assert_eq!(rig.sockets.len(), 1);
}

#[test]
fn commands_that_were_not_read_are_told_once_and_asked_for_again() {
    let mut rig = asking();
    for ms in [1000, 2000, 4000] {
        let fx = rig.c.on_versions(rig.read, Some(supported()));
        rig.apply(fx);
        assert_eq!(rig.c.on_commands(rig.read, None), again_after(ms));
        ask_again(&mut rig);
    }
    assert_eq!(rig.texts(), ["HelpUnavailable"]);
    rig.learn(supported());
    assert_eq!(rig.c.state.commands, table());
    assert_eq!(rig.c.on_versions(rig.read, None), again_after(1000));
}

#[test]
fn an_answer_that_comes_after_the_loss_of_the_core_starts_nothing() {
    for answer in [None, Some(supported())] {
        let mut rig = asking();
        rig.sync("local", false);
        assert_eq!(rig.c.on_versions(rig.read, answer), []);
        assert_eq!(rig.texts(), Vec::<String>::new());
    }
    let mut rig = asking();
    let fx = rig.c.on_versions(rig.read, Some(supported()));
    rig.apply(fx);
    rig.sync("local", false);
    assert_eq!(rig.c.on_commands(rig.read, None), []);
    rig.sync("local", true);
    assert_eq!(rig.versions_asked, 2);
    assert_eq!(rig.texts(), Vec::<String>::new());
}

#[test]
fn only_the_newest_read_is_listened_to() {
    let mut rig = live();
    let older = rig.read;
    rig.deliver(0, json!({"type": "ready", "seq": 1, "reset": true}));
    assert_ne!(rig.read, older);
    assert_eq!(rig.c.on_versions(older, None), []);
    assert_eq!(rig.c.on_commands(older, None), []);
    assert_eq!(rig.c.on_versions(rig.read, None), again_after(1000));
    assert_eq!(rig.c.on_versions(older, None), []);
    rig.learn(supported());
    assert_eq!(rig.texts(), ["VersionsUnavailable"]);
}

#[test]
fn a_closed_console_stops_asking_and_an_opened_one_asks_anew() {
    let mut rig = asking();
    let fx = rig.c.on_versions(rig.read, None);
    rig.apply(fx);
    assert_eq!(rig.timers, [TimerKind::Reading]);
    let before = rig.read;
    rig.open(false);
    assert_eq!(rig.timers, []);
    assert_eq!(rig.c.on_versions(before, None), []);
    rig.open(true);
    assert_eq!(rig.versions_asked, 2);
    rig.learn(supported());
    assert_eq!(rig.sockets.len(), 1);
}

#[test]
fn a_core_that_started_again_leaves_no_wait_from_before() {
    let mut rig = live();
    let fx = rig.c.on_commands(rig.read, None);
    rig.apply(fx);
    assert_eq!(rig.timers, [TimerKind::Reading]);
    rig.deliver(0, json!({"type": "ready", "seq": 1, "reset": true}));
    assert!(!rig.timers.contains(&TimerKind::Reading));
}

#[test]
fn a_console_that_goes_asks_no_more() {
    let mut rig = asking();
    let fx = rig.c.on_versions(rig.read, None);
    rig.apply(fx);
    let fx = rig.c.dispose();
    rig.apply(fx);
    assert_eq!(rig.timers, []);
    assert_eq!(rig.c.on_versions(rig.read, Some(supported())), []);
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
