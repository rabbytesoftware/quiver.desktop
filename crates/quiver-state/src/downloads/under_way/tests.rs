use serde_json::{json, Value};

use super::*;
use crate::domain::{DownloadState, DownloadVerb, Outcome, StepDownload};
use crate::dto::runtime::{to_runtime_update, RuntimeUpdateDto};

const GAME: &str = "github.com/acme/game@stable";
const MEGA: u64 = 1_000_000;

fn update(runtime: Value) -> RuntimeUpdate {
    let mut whole = json!({"namespace": GAME, "state": "installing"});
    let fields = whole.as_object_mut().unwrap();
    fields.extend(runtime.as_object().unwrap().clone());
    let read: RuntimeUpdateDto = serde_json::from_value(whole).unwrap();
    to_runtime_update(read)
}

fn step(
    index: u32,
    status: &str,
    download: Value,
) -> Value {
    let mut step = json!({"index": index, "title": "", "status": status, "type": "fetch"});
    if !download.is_null() {
        step["download"] = download;
    }
    step
}

fn running(
    method: &str,
    steps: Value,
) -> RuntimeUpdate {
    let run = json!({"method": method, "variables": {"REF": "v2"}, "steps": steps});
    update(json!({ "active_run": run }))
}

fn loading(
    received: u64,
    total: u64,
) -> Value {
    json!({"state": "loading", "place": 0, "received": received, "total": total})
}

fn ended(
    method: &str,
    outcome: &str,
    id: &str,
) -> RuntimeUpdate {
    let last = json!({"execution_id": id, "method": method, "outcome": outcome});
    update(json!({"state": "ready", "last_return": last}))
}

fn heard(updates: Vec<(i64, RuntimeUpdate)>) -> UnderWay {
    let mut under_way = UnderWay::default();
    for (at, update) in updates {
        under_way.hear(&update, at);
    }
    under_way
}

#[test]
fn a_run_says_its_file_its_version_and_how_fast_it_comes() {
    let under_way = heard(vec![
        (
            0,
            running(
                "_install",
                json!([step(0, "running", loading(0, 4 * MEGA))]),
            ),
        ),
        (
            1_000,
            running(
                "_install",
                json!([step(0, "running", loading(MEGA, 4 * MEGA))]),
            ),
        ),
    ]);
    let run = &under_way.runs[GAME];
    let expected = StepDownload {
        state: DownloadState::Loading,
        place: 0,
        received: MEGA,
        total: Some(4 * MEGA),
    };
    assert_eq!(run.download(), Some(&expected));
    assert_eq!((run.verb, run.version()), (DownloadVerb::Install, "v2"));
    assert_eq!((run.rate(), run.seconds_left()), (Some(MEGA), Some(3)));
}

#[test]
fn a_message_without_the_download_keeps_what_is_known_of_the_same_step_only() {
    let first = running(
        "_update",
        json!([step(0, "running", loading(MEGA, 2 * MEGA))]),
    );
    let without = running("_update", json!([step(0, "running", Value::Null)]));
    let next = running(
        "_update",
        json!([
            step(0, "completed", Value::Null),
            step(1, "running", Value::Null)
        ]),
    );
    let received = |updates| {
        let under_way = heard(updates);
        let run = &under_way.runs[GAME];
        (run.download().map(|it| it.received), run.received_by_steps)
    };
    let kept = received(vec![(0, first.clone()), (1, without)]);
    assert_eq!(kept, (Some(MEGA), 2 * MEGA));
    assert_eq!(received(vec![(0, first), (1, next)]), (None, 2 * MEGA));
}

#[test]
fn a_new_file_or_a_pause_begins_the_speed_anew() {
    let at = |index, download| running("_install", json!([step(index, "running", download)]));
    let paused = json!({"state": "paused", "place": 0, "received": MEGA});
    for next in [at(1, loading(0, MEGA)), at(0, paused)] {
        let under_way = heard(vec![
            (0, at(0, loading(0, MEGA))),
            (1_000, at(0, loading(MEGA, MEGA))),
            (2_000, next),
        ]);
        assert_eq!(under_way.runs[GAME].rate(), None);
    }
}

#[test]
fn an_end_is_told_when_it_is_the_runs_own_and_went_well_or_failed() {
    let install = || running("_install", json!([step(0, "running", loading(MEGA, MEGA))]));
    for (last, told) in [
        (ended("_install", "success", "2"), Some(Outcome::Success)),
        (ended("_install", "failed", "2"), Some(Outcome::Failed)),
        (ended("_install", "cancelled", "2"), None),
        (ended("_install", "failed", "1"), None),
        (ended("_execute", "failed", "2"), None),
        (update(json!({"state": "absent"})), None),
    ] {
        let before = ended("_install", "failed", "1");
        let under_way = heard(vec![(0, before), (1, install()), (9, last.clone())]);
        assert_eq!(under_way.runs, BTreeMap::new(), "{last:?}");
        let ends: Vec<_> = under_way
            .ended
            .iter()
            .map(|end| {
                (
                    end.last.outcome,
                    end.version.as_str(),
                    end.size,
                    end.ended_at,
                )
            })
            .collect();
        let expected = told.map(|outcome| (outcome, "v2", MEGA, 9));
        assert_eq!(ends, Vec::from_iter(expected), "{last:?}");
    }
}

fn ends(under_way: &UnderWay) -> Vec<(&str, i64)> {
    let ended = under_way.ended.iter();
    ended.map(|end| (end.row.as_str(), end.ended_at)).collect()
}

fn rows(under_way: &UnderWay) -> Vec<&str> {
    under_way.runs.keys().map(String::as_str).collect()
}

#[test]
fn a_run_that_began_again_before_its_end_was_heard_is_another_one() {
    let mut again = running("_install", json!([]));
    again.last_return = ended("_install", "failed", "2").last_return;
    let under_way = heard(vec![(0, running("_install", json!([]))), (5, again)]);
    assert_eq!(ends(&under_way), [(GAME, 5)]);
    assert_eq!(rows(&under_way), [GAME]);
}

#[test]
fn other_methods_are_not_followed() {
    let steps = json!([step(0, "running", loading(0, 1))]);
    for method in ["_execute", "_uninstall", "backup"] {
        let under_way = heard(vec![(0, running(method, steps.clone()))]);
        assert_eq!(under_way.runs, BTreeMap::new(), "{method}");
    }
}

#[test]
fn a_whole_read_ends_what_is_no_longer_there_and_leaves_what_was_heard_since() {
    let other = |update: RuntimeUpdate| RuntimeUpdate {
        namespace: "b@1".into(),
        ..update
    };
    let mut under_way = heard(vec![
        (0, running("_install", json!([]))),
        (0, other(running("_install", json!([])))),
    ]);
    under_way.begin_read();
    under_way.hear(&other(running("_install", json!([]))), 1);
    let old = other(ended("_install", "failed", "0"));
    under_way.read(&[ended("_install", "success", "1"), old], 7);
    assert_eq!(rows(&under_way), ["b@1"]);
    assert_eq!(ends(&under_way), [(GAME, 7)]);

    under_way.begin_read();
    under_way.read(&[], 8);
    assert_eq!(under_way.runs, BTreeMap::new());
    assert_eq!(ends(&under_way), [(GAME, 7)]);
}
