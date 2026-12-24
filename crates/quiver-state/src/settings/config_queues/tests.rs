use serde_json::json;
use tokio::sync::Semaphore;

use super::*;
use crate::core_api::{ApiResult, FakeCoreApi, Method};
use crate::domain::LOCAL_CONNECTION_ID;

const CONFIG: &str = "/v0/config";
const OTHER: &str = "lab";

struct Rig {
    queues: ConfigQueues,
    core: FakeCoreApi,
    go_on: Arc<Semaphore>,
}

fn rig() -> Rig {
    let core = FakeCoreApi::new();
    let config = json!({"running": {}, "configured": {}, "defaults": {}});
    core.route(Method::Get, CONFIG, config);
    let go_on = Arc::new(Semaphore::new(0));
    let held = Arc::clone(&go_on);
    core.route_fn(Method::Patch, CONFIG, move |_| {
        let held = Arc::clone(&held);
        async move {
            held.acquire().await.unwrap().forget();
            let data = Some(json!({"applied": ["a"], "rejected": []}));
            Ok(ApiResult { status: 200, data })
        }
    });
    let queues = ConfigQueues::new(Arc::new(core.clone()), Handle::current());
    Rig {
        queues,
        core,
        go_on,
    }
}

impl Rig {
    fn patches(&self) -> Vec<Value> {
        self.core.bodies(Method::Patch, CONFIG)
    }
}

#[tokio::test]
async fn a_change_goes_out_only_after_the_one_before_was_answered() {
    let rig = rig();
    let [first, second] = [1, 2].map(|patch| rig.queues.patch(LOCAL_CONNECTION_ID, json!(patch)));
    rig.core.wait_calls(Method::Patch, CONFIG, 1).await;
    assert_eq!(rig.patches(), [json!(1)]);
    rig.go_on.add_permits(1);
    assert!(answer_of(first).await.is_ok());
    rig.go_on.add_permits(1);
    assert!(answer_of(second).await.is_ok());
    assert_eq!(rig.patches(), [json!(1), json!(2)]);
}

#[tokio::test]
async fn the_config_is_read_after_the_changes_that_wait() {
    let rig = rig();
    drop(rig.queues.patch(LOCAL_CONNECTION_ID, json!(1)));
    let read = rig.queues.read(LOCAL_CONNECTION_ID);
    rig.core.wait_calls(Method::Patch, CONFIG, 1).await;
    assert_eq!(rig.core.calls_to(Method::Get, CONFIG), 0);
    rig.go_on.add_permits(1);
    assert!(answer_of(read).await.is_ok());
    let after_the_change_and_for_the_page = 2;
    let reads = rig.core.calls_to(Method::Get, CONFIG);
    assert_eq!(reads, after_the_change_and_for_the_page);
}

#[tokio::test]
async fn what_waits_for_a_host_is_never_sent_to_another() {
    let rig = rig();
    let first = rig.queues.patch(LOCAL_CONNECTION_ID, json!(1));
    let second = rig.queues.patch(LOCAL_CONNECTION_ID, json!(2));
    rig.core.wait_calls(Method::Patch, CONFIG, 1).await;
    rig.core.set_active_host(OTHER);
    let changed = crate::Error::HostChanged.to_string();
    rig.go_on.add_permits(1);
    assert!(answer_of(first).await.is_ok());
    assert_eq!(answer_of(second).await, Err(changed.clone()));
    let late = rig.queues.patch(LOCAL_CONNECTION_ID, json!(3));
    assert_eq!(answer_of(late).await, Err(changed.clone()));
    assert_eq!(rig.patches(), [json!(1)]);
}

#[tokio::test]
async fn a_host_that_is_slow_holds_up_no_other() {
    let rig = rig();
    drop(rig.queues.patch(LOCAL_CONNECTION_ID, json!(1)));
    rig.core.wait_calls(Method::Patch, CONFIG, 1).await;
    rig.core.set_active_host(OTHER);
    assert!(answer_of(rig.queues.read(OTHER)).await.is_ok());
}
