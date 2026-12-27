use quiver_state::dto::download::{
    DownloadFailureDto, DownloadJobDto, DownloadMessageDto, DownloadProgressDto, DownloadQueueDto,
};
use serde_json::json;

use super::example::{assert_reads, Check};

const CROWBAR: &str = "github.com/char2cs/crowbar@stable";
const BLENDER: &str = "github.com/acme/blender@stable";
const CROWBAR_JOB: &str = "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913";
const BLENDER_JOB: &str = "77af2c19-e05b-4d86-8f3a-61b9c4d20e7f";

pub const CHECKS: &[Check] = &[
    ("download_list.json", |example| {
        assert_reads(example, queue(waiting_jobs()));
    }),
    ("download_queue.json", |example| {
        assert_reads(example, DownloadMessageDto::Queue(queue(waiting_jobs())));
    }),
    ("download_queue_empty.json", |example| {
        assert_reads(example, DownloadMessageDto::Queue(queue(vec![])));
    }),
    ("download_jobs_finished.json", |example| {
        assert_reads(example, finished_jobs());
    }),
    ("download_job_waiting.json", |example| {
        assert_reads(example, waiting_switch());
    }),
    ("download_progress.json", |example| {
        assert_reads(example, DownloadMessageDto::Progress(known_size()));
    }),
    ("download_progress_unknown_size.json", |example| {
        assert_reads(example, DownloadMessageDto::Progress(unknown_size()));
    }),
];

fn queue(jobs: Vec<DownloadJobDto>) -> DownloadQueueDto {
    DownloadQueueDto {
        paused: false,
        jobs: Some(jobs),
    }
}

fn waiting_jobs() -> Vec<DownloadJobDto> {
    vec![
        DownloadJobDto {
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
            waiting_for: None,
        },
        DownloadJobDto {
            id: BLENDER_JOB.into(),
            namespace: BLENDER.into(),
            verb: "install".into(),
            target_ref: "v5.1.0".into(),
            stage: "queued".into(),
            position: Some(1),
            files: 1,
            received: 0,
            total: None,
            queued_at: "2026-12-23T14:02:40Z".into(),
            switch_to: None,
            failure: None,
            finished_at: None,
            waiting_for: None,
        },
    ]
}

fn finished_jobs() -> Vec<DownloadJobDto> {
    vec![
        installed_site(),
        mismatched_switch(),
        failed_update(),
        cancelled_install(),
    ]
}

fn installed_site() -> DownloadJobDto {
    DownloadJobDto {
        id: "5f0c1d6e-7a3b-4c58-9d21-0e4b8f6a2c71".into(),
        namespace: "github.com/acme/site@stable".into(),
        verb: "install".into(),
        target_ref: "v2.0.1".into(),
        stage: "done".into(),
        position: None,
        files: 2,
        received: 20_971_520,
        total: Some(20_971_520),
        queued_at: "2026-12-23T13:40:02Z".into(),
        switch_to: None,
        failure: None,
        finished_at: Some("2026-12-23T13:41:17Z".into()),
        waiting_for: None,
    }
}

fn mismatched_switch() -> DownloadJobDto {
    let url = "https://github.com/char2cs/crowbar/releases/download/nightly/crowbar.zip";
    DownloadJobDto {
        id: "a1d94f30-26be-4f0e-8c0b-3b7de1905c44".into(),
        namespace: CROWBAR.into(),
        verb: "switch".into(),
        target_ref: "nightly-2026-12-23".into(),
        stage: "failed".into(),
        position: None,
        files: 3,
        received: 176_160_768,
        total: Some(176_160_768),
        queued_at: "2026-12-23T13:44:30Z".into(),
        switch_to: Some("github.com/char2cs/crowbar@nightly".into()),
        failure: Some(DownloadFailureDto {
            code: "checksum_mismatch".into(),
            message: "a file is not the one the manifest names".into(),
            detail: Some(json!({ "url": url })),
        }),
        finished_at: Some("2026-12-23T13:46:05Z".into()),
        waiting_for: None,
    }
}

fn waiting_switch() -> DownloadJobDto {
    DownloadJobDto {
        stage: "installing".into(),
        failure: None,
        finished_at: None,
        waiting_for: Some(CROWBAR.into()),
        ..mismatched_switch()
    }
}

fn failed_update() -> DownloadJobDto {
    DownloadJobDto {
        id: "c83e7b52-914d-4a6f-b7f8-52d06c9e1a08".into(),
        namespace: "github.com/acme/shop@stable".into(),
        verb: "update".into(),
        target_ref: "v3.1.0".into(),
        stage: "failed".into(),
        position: None,
        files: 1,
        received: 5_242_880,
        total: Some(5_242_880),
        queued_at: "2026-12-23T13:50:00Z".into(),
        switch_to: None,
        failure: Some(DownloadFailureDto {
            code: "step_failed".into(),
            message: "a step of the arrow failed".into(),
            detail: None,
        }),
        finished_at: Some("2026-12-23T13:51:12Z".into()),
        waiting_for: None,
    }
}

fn cancelled_install() -> DownloadJobDto {
    DownloadJobDto {
        id: "e4b20f9d-6c17-4d3a-a5e2-9f81c70b3d56".into(),
        namespace: BLENDER.into(),
        verb: "install".into(),
        target_ref: "v5.1.0".into(),
        stage: "cancelled".into(),
        position: None,
        files: 1,
        received: 1_048_576,
        total: None,
        queued_at: "2026-12-23T13:55:00Z".into(),
        switch_to: None,
        failure: None,
        finished_at: Some("2026-12-23T13:55:41Z".into()),
        waiting_for: None,
    }
}

fn known_size() -> DownloadProgressDto {
    DownloadProgressDto {
        job_id: CROWBAR_JOB.into(),
        received: 47_185_920,
        total: Some(176_160_768),
        rate: 3_355_443,
        eta_seconds: Some(39),
    }
}

fn unknown_size() -> DownloadProgressDto {
    DownloadProgressDto {
        job_id: BLENDER_JOB.into(),
        received: 1_048_576,
        total: None,
        rate: 524_288,
        eta_seconds: None,
    }
}
