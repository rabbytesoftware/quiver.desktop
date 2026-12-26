use super::*;

#[test]
fn cancelling_closes_every_running_command_once_and_says_so() {
    let mut rig = live();
    rig.submit("slow");
    rig.submit("slower");
    let effects = rig.c.cancel_running();
    assert_eq!(
        effects,
        [
            ConsoleEffect::CancelExec { run: 0 },
            ConsoleEffect::CancelExec { run: 1 }
        ]
    );
    assert_eq!(rig.c.runs.len(), 0);
    assert!(rig.texts().last().is_some_and(|t| t.contains("Cancelled")));
    assert!(rig.c.cancel_running().is_empty(), "nothing left to cancel");
}

#[test]
fn late_frames_of_a_cancelled_run_are_dropped() {
    let mut rig = live();
    rig.submit("slow");
    rig.c.cancel_running();
    rig.exec(0, out("too late"));
    assert!(!rig.texts().iter().any(|t| t == "too late"));
}

#[test]
fn what_a_stopped_command_left_without_a_line_end_stands_before_the_note() {
    let mut rig = live();
    rig.submit("slow");
    rig.submit("slower");
    rig.exec(0, out("Downloading 40%"));
    rig.exec(1, out("Remove it? "));
    rig.c.cancel_running();
    assert_eq!(
        rig.texts(),
        [
            "$ slow",
            "$ slower",
            "Downloading 40%",
            "Remove it? ",
            "Cancelled"
        ]
    );
}

#[test]
fn another_host_shows_nothing_of_a_command_that_was_not_done() {
    let mut rig = live();
    rig.submit("slow");
    rig.exec(0, out("Downloading 40%"));
    rig.sync("remote", true);
    assert_eq!((rig.texts(), rig.c.running()), (vec![], 0));
}
