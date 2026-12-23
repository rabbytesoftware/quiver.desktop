use quiver_state::domain::{LastReturn, LastReturnDetail, Outcome};
use quiver_state::dto::runtime::RuntimeUpdateDto;
use serde_json::{json, Value};

use super::example::read;

#[test]
fn a_run_beside_the_arrow_reads_while_it_runs_and_after() {
    let running: RuntimeUpdateDto = read("runtime_side_run.json");
    let side = running.side_run.unwrap();
    assert_eq!((side.method.as_str(), side.pid), ("backup", Some(4907)));
    assert_eq!(running.active_run.unwrap().pid, Some(4821));
    assert!(running.last_side_return.is_none());
    let ended: RuntimeUpdateDto = read("runtime_last_side_return.json");
    let last = ended.last_side_return.unwrap();
    assert_eq!(
        (last.method.as_str(), last.outcome),
        ("backup", Outcome::Success)
    );
    assert!(ended.side_run.is_none() && ended.active_run.is_some());
}

#[test]
fn a_return_reads_an_unknown_outcome_and_a_failed_steps_output() {
    assert_eq!(
        read::<LastReturn>("return_unknown.json").outcome,
        Outcome::Unknown
    );
    let failed: LastReturnDetail = read("return_failed_step.json");
    assert_eq!(failed.steps[0].output, None);
    assert_eq!(
        failed.steps[1].output.as_deref(),
        Some("Unpacking files\nNo space left on device\n")
    );
}

#[test]
fn what_an_arrow_prints_reads_as_text() {
    for (name, event, printed) in [
        ("output.json", Value::Null, json!("Unpacking files\nDone\n")),
        (
            "output_text.json",
            json!("output"),
            json!("Listening on 8080\n"),
        ),
        ("output_ended.json", json!("ended"), Value::Null),
    ] {
        let body: Value = read(name);
        assert_eq!(
            (&body["event"], &body["text"]),
            (&event, &printed),
            "{name}"
        );
        assert!(
            body["method"].is_string() && body["execution_id"].is_string(),
            "{name}"
        );
    }
}
