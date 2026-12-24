use serde::Deserialize;

use super::download_progress::DownloadProgressDto;
use super::download_queue::DownloadQueueDto;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "event", rename_all = "lowercase")]
pub enum DownloadMessageDto {
    Queue(DownloadQueueDto),
    Progress(DownloadProgressDto),
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_event_tells_the_queue_from_progress() {
        let queue = json!({"event": "queue", "paused": true, "jobs": []});
        let expected = DownloadQueueDto {
            paused: true,
            jobs: Some(vec![]),
        };
        assert_eq!(
            serde_json::from_value::<DownloadMessageDto>(queue).unwrap(),
            DownloadMessageDto::Queue(expected)
        );
        let progress = json!({"event": "progress", "job_id": "j", "received": 1, "rate": 2});
        let expected = DownloadProgressDto {
            job_id: "j".into(),
            received: 1,
            total: None,
            rate: 2,
            eta_seconds: None,
        };
        assert_eq!(
            serde_json::from_value::<DownloadMessageDto>(progress).unwrap(),
            DownloadMessageDto::Progress(expected)
        );
    }

    #[test]
    fn a_wrong_or_missing_event_is_refused() {
        for message in [
            json!({"paused": false, "jobs": []}),
            json!({"event": "other", "paused": false, "jobs": []}),
            json!({"event": null, "paused": false, "jobs": []}),
            json!({"event": "progress", "paused": false, "jobs": []}),
            json!({"event": "queue", "job_id": "j", "received": 1, "rate": 2}),
        ] {
            let read = serde_json::from_value::<DownloadMessageDto>(message.clone());
            assert!(read.is_err(), "{message}");
        }
    }
}
