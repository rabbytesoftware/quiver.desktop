use quiver_state::domain::{
    DownloadJob, DownloadStage, DownloadVerb, LastReturn, Outcome, StepProgress, StepStatus,
    LOCAL_CONNECTION_ID,
};

use crate::model::AppModel;

const CURRENT: &str = "QUIVER_DEMO_CURRENT";
const MEGABYTE: u64 = 1_000_000;
const RATE: u64 = 3_200_000;
const SECONDS_LEFT: u64 = 38;
const FINISHED_AT: i64 = 1_798_104_600_000;
const REASON: &str = "The checksum of terraria-server.zip does not match the one in the manifest.";

fn job(
    slug: &str,
    verb: DownloadVerb,
    target: &str,
    stage: DownloadStage,
    megabytes: u64,
) -> DownloadJob {
    DownloadJob {
        id: slug.into(),
        namespace: format!("github.com/rabbyte/{slug}"),
        verb,
        target_ref: target.into(),
        stage,
        total: Some(megabytes * MEGABYTE),
        ..DownloadJob::default()
    }
}

fn finished(
    slug: &str,
    verb: DownloadVerb,
    target: &str,
    megabytes: u64,
) -> DownloadJob {
    DownloadJob {
        finished_at: Some(FINISHED_AT),
        received: megabytes * MEGABYTE,
        ..job(slug, verb, target, DownloadStage::Done, megabytes)
    }
}

fn is_current(state: &str) -> bool {
    std::env::var(CURRENT).is_ok_and(|asked| asked == state)
}

fn stage_of_the_current() -> DownloadStage {
    let asked = [
        ("installing", DownloadStage::Installing),
        ("paused", DownloadStage::Paused),
    ];
    let asked = asked.into_iter().find(|(state, _)| is_current(state));
    asked.map_or(DownloadStage::Downloading, |(_, stage)| stage)
}

fn failed_run() -> LastReturn {
    LastReturn {
        outcome: Outcome::Failed,
        steps: vec![StepProgress {
            index: 0,
            title: String::new(),
            status: StepStatus::Failed,
            step_type: "fetch".into(),
            error: Some(REASON.into()),
            note: None,
            output: None,
            download: None,
        }],
        ..LastReturn::default()
    }
}

fn jobs() -> Vec<DownloadJob> {
    use DownloadStage::{Failed, Installing, Waiting};
    use DownloadVerb::{Install, Switch, Update};
    let waiting = [
        DownloadJob {
            received: 45 * MEGABYTE,
            rate: (!is_current("paused")).then_some(RATE),
            seconds_left: (!is_current("paused")).then_some(SECONDS_LEFT),
            ..job("caddy", Update, "v2.9.0", stage_of_the_current(), 168)
        },
        job("minecraft", Update, "v1.21.5", Waiting, 98),
        DownloadJob {
            total: None,
            ..job("postgres", Switch, "v18.0", Waiting, 0)
        },
        job(
            "a-very-long-repository-name-for-one-arrow",
            Install,
            "v0.1.0-nightly.20261224",
            Waiting,
            2400,
        ),
    ];
    let placed = (0..).zip(waiting).map(|(place, job)| DownloadJob {
        position: Some(place),
        ..job
    });
    let failed = DownloadJob {
        finished_at: Some(FINISHED_AT),
        last: Some(failed_run()),
        ..job("terraria", Update, "v1.4.5", Failed, 80)
    };
    let mut jobs: Vec<_> = placed.collect();
    jobs.push(job("redis", Install, "v7.4.1", Installing, 42));
    jobs.extend([
        finished("syncthing", Install, "v1.28.1", 31),
        finished("valheim", Update, "v0.218.15", 1200),
        failed,
    ]);
    jobs
}

pub fn seed(model: &AppModel) {
    model.services.downloads.show(LOCAL_CONNECTION_ID, jobs());
}
