use crate::domain::{
    example_step, ActiveRun, ArrowDetail, ArrowLifecycle, ArrowMethod, ArrowState,
    ArrowStepDefinition, ArrowTarget, AvailableVersion, DownloadFailure, DownloadJob,
    DownloadQueue, DownloadStage, DownloadVerb, StepStatus,
};
use crate::downloads::HostDownloads;
use ArrowState as S;

pub(crate) const GAME: &str = "github.com/acme/game@stable";
pub(crate) const PLATFORM: &str = "linux/amd64";

pub(crate) fn methods() -> Vec<ArrowMethod> {
    [
        ("wipe", &[S::Ready][..]),
        ("backup", &[S::Running]),
        ("restore", &[S::Ready]),
        ("announce", &[S::Running]),
        ("map", &[S::Ready, S::Running]),
    ]
    .map(|(name, states)| ArrowMethod {
        name: name.into(),
        description: String::new(),
        available_in: states.to_vec(),
        steps: vec![step(name, name)],
    })
    .into()
}

pub(crate) fn step(
    title: &str,
    command: &str,
) -> ArrowStepDefinition {
    serde_json::from_value(serde_json::json!({
        "type": "run", "title": title, "command": command,
        "elevated": false, "timeout": ""
    }))
    .unwrap()
}

pub(crate) fn game(state: ArrowState) -> ArrowDetail {
    let lifecycle = ArrowLifecycle {
        install: vec![step("Unpack", "tar"), step("Accept", "accept ${TOKEN}")],
        update: vec![step("Unpack", "tar")],
        execute: vec![step("Serve", "serve --port ${GAME_PORT}")],
        stop: vec![],
        uninstall: vec![],
    };
    let variable = |name: &str| {
        serde_json::from_value(serde_json::json!({
            "name": name, "description": "", "type": "string"
        }))
        .unwrap()
    };
    ArrowDetail {
        namespace: GAME.into(),
        name: "Game".into(),
        user_installed: true,
        state,
        variables: vec![variable("GAME_PORT"), variable("TOKEN")],
        targets: vec![ArrowTarget {
            platform: PLATFORM.into(),
            lifecycle,
            methods: methods(),
            ..ArrowTarget::default()
        }],
        ..ArrowDetail::default()
    }
}

pub(crate) fn with_update(state: ArrowState) -> ArrowDetail {
    ArrowDetail {
        available: Some(AvailableVersion {
            reference: "v2".into(),
            commit: String::new(),
        }),
        ..game(state)
    }
}

pub(crate) fn run(method: &str) -> ActiveRun {
    ActiveRun {
        method: method.into(),
        steps: vec![example_step(0, "Copying", StepStatus::Running)],
        ..ActiveRun::default()
    }
}

pub(crate) fn job(
    verb: DownloadVerb,
    stage: DownloadStage,
    position: Option<u32>,
) -> HostDownloads {
    let failed = stage == DownloadStage::Failed;
    let is_switch = verb == DownloadVerb::Switch;
    HostDownloads {
        queue: DownloadQueue {
            paused: false,
            jobs: vec![DownloadJob {
                id: "j".into(),
                namespace: GAME.into(),
                verb,
                stage,
                position,
                switch_to: is_switch.then(|| "github.com/acme/game@nightly".into()),
                failure: failed.then(|| DownloadFailure {
                    code: "step_failed".into(),
                    message: "a step of the arrow failed".into(),
                    detail: None,
                }),
                ..DownloadJob::default()
            }],
        },
        ..HostDownloads::default()
    }
}
