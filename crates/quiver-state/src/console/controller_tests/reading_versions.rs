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
        let fx = rig.c.timer_elapsed(TimerKind::Versions);
        rig.apply(fx);
    }
    let wanted = [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000];
    let wanted = wanted.map(|ms| ConsoleEffect::StartTimer {
        kind: TimerKind::Versions,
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
    rig.c.on_versions(epoch, None);
    rig.sync("local", false);
    assert_eq!(rig.c.timer_elapsed(TimerKind::Versions), []);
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
    let held = rig.c.replay.as_ref().unwrap();
    assert_eq!(held.len(), BUFFER_CAP);
    assert_eq!(held.last(), Some(&parse_log_frame(&log(last, "line"))));
}
