use quiver_state::dto::download::{DownloadJobDto, DownloadProgressDto, DownloadQueueDto};

use super::example::read;

const CROWBAR: &str = "github.com/char2cs/crowbar@stable";
const CROWBAR_JOB: &str = "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913";
const BLENDER_JOB: &str = "77af2c19-e05b-4d86-8f3a-61b9c4d20e7f";

fn waiting_jobs() -> Vec<DownloadJobDto> {
    let crowbar = DownloadJobDto {
        id: CROWBAR_JOB.into(),
        namespace: CROWBAR.into(),
        verb: "update".into(),
        target_ref: "v1.5.0".into(),
        stage: "downloading".into(),
        position: Some(0),
        files: 3,
        received: 41_943_040,
        total: Some(176_160_768),
        queued_at: "2026-12-23T14:02:11Z".into(),
        switch_to: None,
        failure: None,
        finished_at: None,
    };
    let blender = DownloadJobDto {
        id: BLENDER_JOB.into(),
        namespace: "github.com/acme/blender@stable".into(),
        verb: "install".into(),
        target_ref: "v5.1.0".into(),
        stage: "queued".into(),
        position: Some(1),
        files: 1,
        received: 0,
        total: None,
        queued_at: "2026-12-23T14:02:40Z".into(),
        ..crowbar.clone()
    };
    vec![crowbar, blender]
}

#[test]
fn the_queue_reads_the_same_from_the_stream_and_from_a_read() {
    for name in ["download_queue.json", "download_list.json"] {
        let queue: DownloadQueueDto = read(name);
        assert!(!queue.paused);
        assert_eq!(queue.jobs, Some(waiting_jobs()), "{name}");
    }
    let empty: DownloadQueueDto = read("download_queue_empty.json");
    assert_eq!((empty.paused, empty.jobs), (false, Some(vec![])));
}

#[test]
fn finished_jobs_say_how_they_ended() {
    let jobs: Vec<DownloadJobDto> = read("download_jobs_finished.json");
    let stages: Vec<&str> = jobs.iter().map(|job| job.stage.as_str()).collect();
    assert_eq!(stages, ["done", "failed", "failed", "cancelled"]);
    assert!(jobs
        .iter()
        .all(|job| job.position.is_none() && job.finished_at.is_some()));
    assert_eq!(
        jobs[1].switch_to.as_deref(),
        Some("github.com/char2cs/crowbar@nightly")
    );
    let mismatch = jobs[1].failure.as_ref().unwrap();
    assert_eq!(mismatch.code, "checksum_mismatch");
    assert!(mismatch.detail.as_ref().unwrap()["url"].is_string());
    let step = jobs[2].failure.as_ref().unwrap();
    assert_eq!(
        (step.code.as_str(), step.message.as_str(), &step.detail),
        ("step_failed", "a step of the arrow failed", &None)
    );
    assert_eq!((jobs[3].total, &jobs[3].failure), (None, &None));
}

#[test]
fn progress_reads_with_and_without_a_size() {
    let known = DownloadProgressDto {
        job_id: CROWBAR_JOB.into(),
        received: 47_185_920,
        total: Some(176_160_768),
        rate: 3_355_443,
        eta_seconds: Some(39),
    };
    let unknown = DownloadProgressDto {
        job_id: BLENDER_JOB.into(),
        received: 1_048_576,
        total: None,
        rate: 524_288,
        eta_seconds: None,
    };
    for (name, expected) in [
        ("download_progress.json", known),
        ("download_progress_unknown_size.json", unknown),
    ] {
        assert_eq!(read::<DownloadProgressDto>(name), expected);
    }
}
