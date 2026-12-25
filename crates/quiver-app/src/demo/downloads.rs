use quiver_state::domain::{
    DownloadFailure, DownloadJob, DownloadProgress, DownloadQueue, DownloadStage, DownloadVerb,
    LOCAL_CONNECTION_ID,
};

use crate::model::AppModel;

const CURRENT: &str = "QUIVER_DEMO_CURRENT";
const MEGABYTE: u64 = 1_000_000;
const RATE: u64 = 3_200_000;
const SECONDS_LEFT: u64 = 38;
const FINISHED_AT: &str = "2026-12-24T09:30:00Z";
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
        files: 1,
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
        finished_at: Some(FINISHED_AT.into()),
        ..job(slug, verb, target, DownloadStage::Done, megabytes)
    }
}

fn is_current(state: &str) -> bool {
    std::env::var(CURRENT).is_ok_and(|asked| asked == state)
}

fn stage_of_the_current() -> DownloadStage {
    match is_current("installing") {
        true => DownloadStage::Installing,
        false => DownloadStage::Downloading,
    }
}

fn jobs() -> Vec<DownloadJob> {
    use DownloadStage::{Failed, Installing, Queued};
    use DownloadVerb::{Install, Switch, Update};
    let waiting = [
        job("caddy", Update, "v2.9.0", stage_of_the_current(), 168),
        job("minecraft", Update, "v1.21.5", Queued, 98),
        DownloadJob {
            total: None,
            ..job("postgres", Switch, "v18.0", Queued, 0)
        },
        job(
            "a-very-long-repository-name-for-one-arrow",
            Install,
            "v0.1.0-nightly.20261224",
            Queued,
            2400,
        ),
    ];
    let placed = (0..).zip(waiting).map(|(place, job)| DownloadJob {
        position: Some(place),
        ..job
    });
    let failed = DownloadJob {
        finished_at: Some(FINISHED_AT.into()),
        failure: Some(DownloadFailure {
            message: REASON.into(),
            ..DownloadFailure::default()
        }),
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
    let downloads = &model.services.downloads;
    let queue = DownloadQueue {
        paused: is_current("paused"),
        jobs: jobs(),
    };
    downloads.set_queue(LOCAL_CONNECTION_ID, queue);
    let progress = DownloadProgress {
        job_id: "caddy".into(),
        received: 45 * MEGABYTE,
        total: Some(168 * MEGABYTE),
        rate: RATE,
        eta_seconds: Some(SECONDS_LEFT),
    };
    downloads.set_progress(LOCAL_CONNECTION_ID, progress);
}
