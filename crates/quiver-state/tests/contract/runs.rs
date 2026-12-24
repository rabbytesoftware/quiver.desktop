use std::collections::BTreeMap;

use quiver_state::domain::{ActiveRun, ArrowState, LastReturn, Outcome, StepProgress, StepStatus};
use quiver_state::dto::runtime::RuntimeUpdateDto;
use serde_json::json;

use super::example::{assert_reads, Check};

const EXECUTION: &str = "9c1e4b7a-d206-4f58-8e3d-75a1f0c62b94";
const SIDE_EXECUTION: &str = "b7206fd4-1c8e-4a35-93d9-e8f5a04c7b12";
const INSTALLATION: &str = "41aa6d0e-58c3-4b92-a7f1-0c9e2d84b635";
const INSTALL_JOB: &str = "5b0f8c1e-7d2a-4c36-9a51-e4d7b3f06a28";

pub const CHECKS: &[Check] = &[
    ("runtime_side_run.json", |example| {
        assert_reads(example, backing_up());
    }),
    ("runtime_last_side_return.json", |example| {
        assert_reads(example, backed_up());
    }),
    ("return_unknown.json", |example| {
        assert_reads(example, unknown());
    }),
    ("return_failed_step.json", |example| {
        assert_reads(example, failed());
    }),
    ("output.json", |example| {
        let printed = json!({
            "method": "install",
            "execution_id": INSTALLATION,
            "text": "Unpacking files\nDone\n",
            "truncated": true,
            "running": false,
        });
        assert_reads(example, printed);
    }),
    ("output_text.json", |example| {
        let printed = json!({
            "event": "output",
            "method": "execute",
            "execution_id": EXECUTION,
            "text": "Listening on 8080\n",
        });
        assert_reads(example, printed);
    }),
    ("output_ended.json", |example| {
        let ended = json!({
            "event": "ended",
            "method": "execute",
            "execution_id": EXECUTION,
        });
        assert_reads(example, ended);
    }),
];

fn step(
    title: &str,
    status: StepStatus,
) -> StepProgress {
    StepProgress {
        index: 0,
        title: title.into(),
        status,
        step_type: "run".into(),
        error: None,
        note: None,
        output: None,
    }
}

fn run(
    method: &str,
    pid: u32,
    title: &str,
) -> ActiveRun {
    ActiveRun {
        method: method.into(),
        pid: Some(pid),
        variables: BTreeMap::new(),
        steps: vec![step(title, StepStatus::Running)],
        surface: None,
    }
}

fn ended(
    execution_id: &str,
    method: &str,
    outcome: Outcome,
    steps: Vec<StepProgress>,
) -> LastReturn {
    LastReturn {
        execution_id: Some(execution_id.into()),
        job_id: None,
        method: method.into(),
        outcome,
        variables: BTreeMap::new(),
        steps,
    }
}

fn running_game() -> RuntimeUpdateDto {
    RuntimeUpdateDto {
        namespace: "github.com/acme/game@stable".into(),
        state: ArrowState::Running,
        active_run: Some(run("_execute", 4821, "Starting the server")),
        last_return: None,
        side_run: None,
        last_side_return: None,
    }
}

fn backing_up() -> RuntimeUpdateDto {
    RuntimeUpdateDto {
        side_run: Some(run("backup", 4907, "Saving the world")),
        ..running_game()
    }
}

fn backed_up() -> RuntimeUpdateDto {
    let steps = vec![step("Saving the world", StepStatus::Completed)];
    RuntimeUpdateDto {
        last_side_return: Some(ended(SIDE_EXECUTION, "backup", Outcome::Success, steps)),
        ..running_game()
    }
}

fn unknown() -> LastReturn {
    let steps = vec![step("Starting the server", StepStatus::Running)];
    ended(EXECUTION, "_execute", Outcome::Unknown, steps)
}

fn failed() -> LastReturn {
    let steps = vec![
        StepProgress {
            step_type: "fetch".into(),
            ..step("Downloading", StepStatus::Completed)
        },
        StepProgress {
            index: 1,
            error: Some("exit status 1".into()),
            output: Some("Unpacking files\nNo space left on device\n".into()),
            ..step("Unpacking", StepStatus::Failed)
        },
    ];
    LastReturn {
        job_id: Some(INSTALL_JOB.into()),
        ..ended(INSTALLATION, "_install", Outcome::Failed, steps)
    }
}
