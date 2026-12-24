use crate::domain::{
    ActiveRun, ArrowDetail, ArrowLifecycle, ArrowRequirement, ArrowState, ArrowStepDefinition,
    ArrowTarget, AvailableVersion, DownloadFailure, DownloadJob, DownloadQueue, DownloadStage,
    DownloadVerb, MethodKind, OfferedMethod, StepProgress, StepStatus,
};
use crate::downloads::HostDownloads;
use ArrowState as S;

pub(super) const GAME: &str = "github.com/acme/game@stable";
pub(super) const PLATFORM: &str = "linux/amd64";

pub(super) fn offered(
    name: &str,
    kind: MethodKind,
    available_in: &[ArrowState],
) -> OfferedMethod {
    OfferedMethod {
        name: name.into(),
        kind,
        available_in: available_in.to_vec(),
        ..OfferedMethod::default()
    }
}

pub(super) fn methods() -> Vec<OfferedMethod> {
    let lifecycle = ["install", "update", "execute", "stop", "uninstall"]
        .map(|name| offered(name, MethodKind::Lifecycle, &[]));
    let custom = [
        ("wipe", &[S::Ready][..]),
        ("backup", &[S::Running]),
        ("restore", &[S::Ready]),
        ("announce", &[S::Running]),
        ("map", &[S::Ready, S::Running]),
    ]
    .map(|(name, states)| offered(name, MethodKind::Custom, states));
    lifecycle.into_iter().chain(custom).collect()
}

pub(super) fn step(
    title: &str,
    command: &str,
) -> ArrowStepDefinition {
    serde_json::from_value(serde_json::json!({
        "type": "run", "title": title, "command": command,
        "elevated": false, "timeout": ""
    }))
    .unwrap()
}

pub(super) fn game(state: ArrowState) -> ArrowDetail {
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
        methods: Some(methods()),
        variables: vec![variable("GAME_PORT"), variable("TOKEN")],
        targets: vec![ArrowTarget {
            platform: PLATFORM.into(),
            requirement: ArrowRequirement::default(),
            lifecycle,
            methods: vec![],
        }],
        ..ArrowDetail::default()
    }
}

pub(super) fn with_update(state: ArrowState) -> ArrowDetail {
    ArrowDetail {
        available: Some(AvailableVersion {
            reference: "v2".into(),
            commit: String::new(),
        }),
        ..game(state)
    }
}

pub(super) fn run(method: &str) -> ActiveRun {
    ActiveRun {
        method: method.into(),
        steps: vec![StepProgress {
            index: 0,
            title: "Copying".into(),
            status: StepStatus::Running,
            step_type: "run".into(),
            error: None,
            note: None,
            output: None,
        }],
        ..ActiveRun::default()
    }
}

pub(super) fn job(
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
