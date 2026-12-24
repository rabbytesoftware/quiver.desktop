use super::{DownloadFailureDto, DownloadJobDto, DownloadProgressDto, DownloadQueueDto};
use crate::domain::{
    DownloadFailure, DownloadJob, DownloadProgress, DownloadQueue, DownloadStage, DownloadVerb,
};

fn to_download_failure(dto: DownloadFailureDto) -> DownloadFailure {
    DownloadFailure {
        code: dto.code,
        message: dto.message,
        detail: dto.detail,
    }
}

fn to_download_job(dto: DownloadJobDto) -> Option<DownloadJob> {
    let (Some(verb), Some(stage)) = (
        DownloadVerb::parse(&dto.verb),
        DownloadStage::parse(&dto.stage),
    ) else {
        log::warn!(
            "downloads: job {} is a {} in stage {}, which this version does not know",
            dto.id,
            dto.verb,
            dto.stage
        );
        return None;
    };
    Some(DownloadJob {
        id: dto.id,
        namespace: dto.namespace,
        verb,
        target_ref: dto.target_ref,
        stage,
        position: dto.position,
        files: dto.files,
        received: dto.received,
        total: dto.total,
        queued_at: dto.queued_at,
        switch_to: dto.switch_to,
        failure: dto.failure.map(to_download_failure),
        finished_at: dto.finished_at,
        waiting_for: dto.waiting_for,
    })
}

pub fn to_download_queue(dto: DownloadQueueDto) -> DownloadQueue {
    DownloadQueue {
        paused: dto.paused,
        jobs: dto
            .jobs
            .unwrap_or_default()
            .into_iter()
            .filter_map(to_download_job)
            .collect(),
    }
}

pub fn to_download_progress(dto: DownloadProgressDto) -> DownloadProgress {
    DownloadProgress {
        job_id: dto.job_id,
        received: dto.received,
        total: dto.total,
        rate: dto.rate,
        eta_seconds: dto.eta_seconds,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const FINISHED: &str =
        include_str!("../../../tests/fixtures/contract/download_jobs_finished.json");

    fn read_queue(value: serde_json::Value) -> DownloadQueue {
        to_download_queue(serde_json::from_value(value).unwrap())
    }

    #[test]
    fn reads_a_failed_switch_whole() {
        let jobs: serde_json::Value = serde_json::from_str(FINISHED).unwrap();
        let queue = read_queue(json!({"event": "queue", "paused": false, "jobs": jobs}));
        assert_eq!(
            queue.jobs[1],
            DownloadJob {
                id: "a1d94f30-26be-4f0e-8c0b-3b7de1905c44".into(),
                namespace: "github.com/char2cs/crowbar@stable".into(),
                verb: DownloadVerb::Switch,
                target_ref: "nightly-2026-12-23".into(),
                stage: DownloadStage::Failed,
                position: None,
                files: 3,
                received: 176_160_768,
                total: Some(176_160_768),
                queued_at: "2026-12-23T13:44:30Z".into(),
                switch_to: Some("github.com/char2cs/crowbar@nightly".into()),
                failure: Some(DownloadFailure {
                    code: "checksum_mismatch".into(),
                    message: "a file is not the one the manifest names".into(),
                    detail: Some(json!({
                        "url": "https://github.com/char2cs/crowbar/releases/download/nightly/crowbar.zip"
                    })),
                }),
                finished_at: Some("2026-12-23T13:46:05Z".into()),
                waiting_for: None,
            }
        );
    }

    #[test]
    fn a_job_says_what_it_waits_for_only_while_core_does() {
        let mut job = json!({
            "id": "1", "namespace": "github.com/a/game@v1", "verb": "switch", "stage": "installing"
        });
        let waits_for = |job: &serde_json::Value| {
            let queue = read_queue(json!({"event": "queue", "paused": false, "jobs": [job]}));
            queue.jobs[0].waiting_for.clone()
        };
        assert_eq!(waits_for(&job), None);
        job["waiting_for"] = json!("github.com/a/game@v1");
        assert_eq!(waits_for(&job), Some("github.com/a/game@v1".into()));
    }

    #[test]
    fn a_queue_without_jobs_is_empty_and_an_unknown_stage_is_left_out() {
        assert_eq!(
            read_queue(json!({"paused": true, "jobs": null})),
            DownloadQueue {
                paused: true,
                jobs: vec![]
            }
        );
        let odd = json!({"id": "1", "namespace": "a@1", "verb": "install", "stage": "verifying"});
        assert_eq!(
            read_queue(json!({"paused": false, "jobs": [odd]})),
            DownloadQueue::default()
        );
    }

    #[test]
    fn progress_keeps_what_is_not_known_unknown() {
        let dto = serde_json::from_value(json!({"job_id": "1", "received": 5, "rate": 2})).unwrap();
        assert_eq!(
            to_download_progress(dto),
            DownloadProgress {
                job_id: "1".into(),
                received: 5,
                total: None,
                rate: 2,
                eta_seconds: None,
            }
        );
    }
}
