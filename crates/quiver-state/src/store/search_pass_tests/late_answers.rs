use tokio::sync::mpsc;

use super::*;
use crate::core_api::ApiResult;

struct Held {
    answer: Arc<Notify>,
    taken: mpsc::UnboundedReceiver<()>,
}

fn hold(
    api: &FakeCoreApi,
    path: &str,
    found: &'static str,
) -> Held {
    let answer = Arc::new(Notify::new());
    let (tell, taken) = mpsc::unbounded_channel();
    let waiting = answer.clone();
    api.route_fn(Method::Get, path, move |_| {
        let (waiting, tell) = (waiting.clone(), tell.clone());
        async move {
            waiting.notified().await;
            tell.send(()).expect("somebody waits for the answer");
            let data = Some(json!([result(found)]));
            Ok(ApiResult { status: 200, data })
        }
    });
    Held { answer, taken }
}

impl Held {
    async fn answers(mut self) {
        self.answer.notify_one();
        self.taken.recv().await.expect("the answer was taken");
    }
}

fn found(store: &SearchStore) -> Vec<String> {
    let found = store.snapshot().local.into_iter();
    found.map(|entry| entry.namespace).collect()
}

const OF_THE_HOST_BEFORE: &str = "github.com/a/before";
const OF_THE_HOST_NOW: &str = "github.com/a/now";

#[tokio::test(start_paused = true)]
async fn an_answer_of_the_host_before_is_dropped_whenever_it_comes() {
    for comes_first in [true, false] {
        let rig = rig();
        let before = hold(&rig.api, LANE_A, OF_THE_HOST_BEFORE);
        let there = FakeCoreApi::new();
        let now = hold(&there, LANE_A, OF_THE_HOST_NOW);
        rig.controller.set_query("server", false);
        rig.api.wait_call(Method::Get, LANE_A).await;
        rig.controller.dispose();
        let next = SearchController::new(Arc::new(there.clone()), rig.store.clone());
        next.set_query("server", false);
        there.wait_call(Method::Get, LANE_A).await;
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
