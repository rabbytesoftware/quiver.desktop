use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::fake_change::Change;
use super::fake_queue::{Answer, FakeQueue};
use super::FakeCoreApi;
use crate::core_api::{ApiResult, Method};

const PATH: &str = "/v0/download";
const OK: u16 = 200;

type Queue = Arc<Mutex<FakeQueue>>;

fn answer(result: Answer) -> impl Future<Output = Answer> + Send {
    std::future::ready(result)
}

fn target_of(body: Option<&Value>) -> usize {
    body.and_then(|body| body["position"].as_u64())
        .and_then(|position| usize::try_from(position).ok())
        .unwrap_or_default()
}

impl FakeCoreApi {
    fn publish_queue(
        &self,
        queue: &Queue,
    ) {
        let message = queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .message();
        self.send_on_open(PATH, &message);
        self.send_to_open_streams(PATH, &message);
    }

    fn change_queue(
        &self,
        queue: &Queue,
        id: &str,
        change: Change,
    ) -> Answer {
        let answer = queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .change(id, change)?;
        self.publish_queue(queue);
        Ok(answer)
    }

    fn route_job(
        &self,
        queue: &Queue,
        id: &str,
    ) {
        for (method, action, change) in [
            (Method::Post, "/pause", Change::Pause),
            (Method::Post, "/resume", Change::Resume),
            (Method::Delete, "", Change::Cancel),
        ] {
            let (fake, queue, job) = (self.clone(), queue.clone(), id.to_string());
            self.route_fn(method, &format!("{PATH}/{id}{action}"), move |_| {
                answer(fake.change_queue(&queue, &job, change))
            });
        }
        let (fake, queue, job) = (self.clone(), queue.clone(), id.to_string());
        self.route_fn(Method::Post, &format!("{PATH}/{id}/move"), move |body| {
            let change = Change::Move(target_of(body.as_ref()));
            answer(fake.change_queue(&queue, &job, change))
        });
    }

    fn clear_queue(
        &self,
        queue: &Queue,
    ) -> Answer {
        queue.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.publish_queue(queue);
        Ok(ApiResult {
            status: OK,
            data: None,
        })
    }

    pub fn answer_downloads(
        &self,
        example: &Value,
    ) {
        let queue = Arc::new(Mutex::new(FakeQueue::from_example(example)));
        let ids = queue.lock().unwrap_or_else(PoisonError::into_inner).ids();
        for id in ids {
            self.route_job(&queue, &id);
        }
        let read = queue.clone();
        self.route_fn(Method::Get, PATH, move |_| {
            let body = read.lock().unwrap_or_else(PoisonError::into_inner).body();
            answer(Ok(ApiResult {
                status: OK,
                data: Some(body),
            }))
        });
        let (fake, cleared) = (self.clone(), queue.clone());
        self.route_fn(Method::Delete, PATH, move |_| {
            answer(fake.clear_queue(&cleared))
        });
        self.publish_queue(&queue);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{CoreApi, CoreApiExt};

    const CROWBAR: &str = "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913";
    const BLENDER: &str = "77af2c19-e05b-4d86-8f3a-61b9c4d20e7f";

    async fn queue(api: &FakeCoreApi) -> Value {
        let body = api.get_json(PATH).await.unwrap();
        let jobs: Vec<Value> = body["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|job| json!([job["id"], job["stage"], job["position"]]))
            .collect();
        json!([body["paused"], jobs])
    }

    async fn code(
        api: &FakeCoreApi,
        method: Method,
        path: String,
    ) -> (u16, String) {
        let refused = api.request(method, &path, None).await.unwrap_err();
        (refused.status, refused.code.unwrap())
    }

    #[tokio::test]
    async fn download_now_puts_a_job_first_and_the_stream_says_so() {
        let api = FakeCoreApi::with_examples().unwrap();
        let mut stream = api.open_stream(PATH).await.unwrap();
        stream.next().await;
        api.send(
            Method::Post,
            &format!("{PATH}/{BLENDER}/move"),
            Some(json!({"position": 0})),
        )
        .await
        .unwrap();
        let expected = json!([false, [[BLENDER, "downloading", 0], [CROWBAR, "queued", 1]]]);
        assert_eq!(queue(&api).await, expected);
        let crate::core_api::StreamEvent::Message(message) = stream.next().await else {
            panic!("a message");
        };
        let message: Value = serde_json::from_str(&message).unwrap();
        assert_eq!(
            (&message["event"], &message["jobs"][0]["id"]),
            (&json!("queue"), &json!(BLENDER))
        );
    }

    #[tokio::test]
    async fn a_pause_holds_the_front_until_resumed_or_another_job_goes_first() {
        let api = FakeCoreApi::with_examples().unwrap();
        let post = |job: &'static str, action: &'static str, body: Option<Value>| {
            let api = api.clone();
            async move {
                let path = format!("{PATH}/{job}/{action}");
                api.send(Method::Post, &path, body).await.unwrap();
            }
        };
        let paused = json!([true, [[CROWBAR, "queued", 0], [BLENDER, "queued", 1]]]);
        let running = json!([false, [[CROWBAR, "downloading", 0], [BLENDER, "queued", 1]]]);
        post(CROWBAR, "pause", None).await;
        assert_eq!(queue(&api).await, paused);
        post(CROWBAR, "resume", None).await;
        assert_eq!(queue(&api).await, running);
        post(CROWBAR, "pause", None).await;
        post(BLENDER, "move", Some(json!({"position": 0}))).await;
        assert_eq!(queue(&api).await[0], false);
    }

    #[tokio::test]
    async fn a_cancelled_job_ends_and_clearing_takes_it_away() {
        let api = FakeCoreApi::with_examples().unwrap();
        api.send(Method::Delete, &format!("{PATH}/{CROWBAR}"), None)
            .await
            .unwrap();
        let cancelled = json!([
            false,
            [[BLENDER, "downloading", 0], [CROWBAR, "cancelled", null]]
        ]);
        assert_eq!(queue(&api).await, cancelled);
        assert_eq!(
            code(&api, Method::Post, format!("{PATH}/{CROWBAR}/pause")).await,
            (422, "download_finished".into())
        );
        api.send(Method::Delete, PATH, None).await.unwrap();
        assert_eq!(
            queue(&api).await,
            json!([false, [[BLENDER, "downloading", 0]]])
        );
        assert_eq!(
            code(&api, Method::Post, format!("{PATH}/{CROWBAR}/pause")).await,
            (404, "download_not_found".into())
        );
    }

    #[tokio::test]
    async fn only_the_front_can_be_paused_and_nothing_once_the_steps_started() {
        let api = FakeCoreApi::with_examples().unwrap();
        assert_eq!(
            code(&api, Method::Post, format!("{PATH}/{BLENDER}/pause")).await,
            (422, "download_not_front".into())
        );
        let installing = json!({"id": "i", "stage": "installing", "position": null});
        api.answer_downloads(&json!({"paused": false, "jobs": [installing]}));
        for (method, path) in [
            (Method::Post, format!("{PATH}/i/move")),
            (Method::Delete, format!("{PATH}/i")),
        ] {
            assert_eq!(
                code(&api, method, path).await,
                (422, "download_already_installing".into())
            );
        }
    }
}
