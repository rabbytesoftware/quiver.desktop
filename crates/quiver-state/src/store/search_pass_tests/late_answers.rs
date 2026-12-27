use tokio::sync::mpsc;

use super::*;
use crate::core_api::ApiResult;

struct Held {
    answer: Arc<Notify>,
    ended: mpsc::UnboundedReceiver<()>,
}

struct TellsItsEnd(mpsc::UnboundedSender<()>);

impl Drop for TellsItsEnd {
    fn drop(&mut self) {
        self.0.send(()).expect("somebody waits for the end");
    }
}

fn hold(
    api: &FakeCoreApi,
    path: &str,
    found: &'static str,
) -> Held {
    let answer = Arc::new(Notify::new());
    let (tell, ended) = mpsc::unbounded_channel();
    let waiting = answer.clone();
    api.route_fn(Method::Get, path, move |_| {
        let (waiting, end) = (waiting.clone(), TellsItsEnd(tell.clone()));
        async move {
            waiting.notified().await;
            drop(end);
            let data = Some(json!([result(found)]));
            Ok(ApiResult { status: 200, data })
        }
    });
    Held { answer, ended }
}

impl Held {
    async fn answers(mut self) {
        self.answer.notify_one();
        self.ended.recv().await.expect("the answer was taken");
    }
}

fn found(store: &SearchStore) -> Vec<String> {
    let found = store.snapshot().local.into_iter();
    found.map(|entry| entry.namespace).collect()
}

const THERE: &str = "/v0/search?q=server&limit=100&os=darwin%2Farm64";
const OF_THE_HOST_BEFORE: &str = "github.com/a/before";
const OF_THE_HOST_NOW: &str = "github.com/a/now";

#[tokio::test(start_paused = true)]
async fn an_answer_of_the_host_before_is_dropped_whenever_it_comes() {
    for comes_first in [true, false] {
        let rig = rig();
        let before = hold(&rig.api, LANE_A, OF_THE_HOST_BEFORE);
        let now = hold(&rig.api, THERE, OF_THE_HOST_NOW);
        rig.controller.set_query("server", false);
        rig.api.wait_call(Method::Get, LANE_A).await;
        rig.controller.dispose();
        let api = Arc::new(rig.api.clone());
        let mac = Arc::new(MadeFor(Some("darwin/arm64")));
        let next = SearchController::new(api, rig.store.clone(), mac);
        next.set_query("server", false);
        rig.api.wait_call(Method::Get, THERE).await;
        if comes_first {
            before.answers().await;
            assert_eq!(found(&rig.store), Vec::<String>::new());
            assert_eq!(rig.store.snapshot().phase, SearchPhase::Idle);
            now.answers().await;
            rig.wait_phase(SearchPhase::Local).await;
        } else {
            now.answers().await;
            rig.wait_phase(SearchPhase::Local).await;
            before.answers().await;
        }
        assert_eq!(found(&rig.store), [OF_THE_HOST_NOW], "{comes_first}");
    }
}
