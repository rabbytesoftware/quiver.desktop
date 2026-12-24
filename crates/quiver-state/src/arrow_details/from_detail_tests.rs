use std::collections::BTreeMap;

use super::*;
use crate::domain::{ArrowLifecycle, ArrowState, ArrowTarget, AvailableVersion, Outcome, StepBase};

fn run_step(command: Overridable<String>) -> ArrowStepDefinition {
    ArrowStepDefinition::Run {
        base: StepBase {
            title: "Run".into(),
            exit_on_failure: None,
        },
        command,
        elevated: Overridable::Plain(false),
        timeout: Overridable::Plain(String::new()),
    }
}

fn target(platform: &str) -> ArrowTarget {
    ArrowTarget {
        platform: platform.into(),
        lifecycle: ArrowLifecycle {
            execute: vec![run_step(Overridable::Plain(platform.into()))],
            ..ArrowLifecycle::default()
        },
        ..ArrowTarget::default()
    }
}

fn detail(available: &str) -> ArrowDetail {
    ArrowDetail {
        namespace: "github.com/rabbyte/minecraft@stable".into(),
        name: "Minecraft".into(),
        targets: vec![target("linux/amd64"), target("windows/amd64")],
        state: ArrowState::Ready,
        user_installed: true,
        resolved_ref: "v1.21.4".into(),
        available: Some(AvailableVersion {
            reference: available.into(),
            commit: String::new(),
        }),
        ..ArrowDetail::default()
    }
}

#[test]
fn facts_follow_the_target_of_this_machine_or_the_first_one() {
    for (platform, command) in [
        ("windows/amd64", "windows/amd64"),
        ("darwin/arm64", "linux/amd64"),
    ] {
        let expected = ArrowFacts {
            namespace: "github.com/rabbyte/minecraft@stable".into(),
            name: "Minecraft".into(),
            resolved_ref: "v1.21.4".into(),
            state: RunState::Ready,
            user_installed: true,
            available_ref: Some("v1.21.5".into()),
            variable_names: Vec::new(),
            lifecycle: Some(LifecycleFacts {
                execute: vec![StepSpec {
                    title: "Run".into(),
                    step_type: "run".into(),
                    command: Some(command.into()),
                }],
                ..LifecycleFacts::default()
            }),
        };
        assert_eq!(facts_from_detail(&detail("v1.21.5"), platform), expected);
    }
}

#[test]
fn no_target_means_no_lifecycle_and_an_empty_version_is_no_update() {
    let without_targets = ArrowDetail {
        targets: Vec::new(),
        ..detail("")
    };
    let facts = facts_from_detail(&without_targets, "linux/amd64");
    assert_eq!((facts.lifecycle, facts.available_ref), (None, None));
}

#[test]
fn a_command_of_each_platform_is_the_one_of_the_machine_or_the_default() {
    let step = run_step(Overridable::PerPlatform(BTreeMap::from([
        ("default".to_owned(), "sh run".to_owned()),
        ("windows/amd64".to_owned(), "run.exe".to_owned()),
    ])));
    for (platform, command) in [("windows/amd64", "run.exe"), ("linux/amd64", "sh run")] {
        assert_eq!(step_spec(&step, platform).command.as_deref(), Some(command));
    }
}

#[test]
fn the_last_run_keeps_its_outcome_and_the_failed_steps_error_and_output() {
    let failed: LastReturn = serde_json::from_str(include_str!(
        "../../tests/fixtures/contract/return_failed_step.json"
    ))
    .unwrap();
    assert_eq!(
        last_run_facts(&failed),
        LastRunFacts {
            method: "_install".into(),
            outcome: Outcome::Failed,
            failed_step_error: Some("exit status 1".into()),
            failed_step_output: Some("Unpacking files\nNo space left on device\n".into()),
        }
    );
    let unknown: LastReturn = serde_json::from_str(include_str!(
        "../../tests/fixtures/contract/return_unknown.json"
    ))
    .unwrap();
    assert_eq!(
        last_run_facts(&unknown),
        LastRunFacts {
            method: "_execute".into(),
            outcome: Outcome::Unknown,
            ..LastRunFacts::default()
        }
    );
}
