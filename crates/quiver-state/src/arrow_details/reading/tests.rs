use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use super::*;
use crate::core_api::{CoreApi, FakeCoreApi, Method};
use crate::domain::{ConnectionStatus, LOCAL_CONNECTION_ID};
use crate::observable::Store;
use crate::persistence::ArrowCatalogRecord;
use crate::queries::keys::arrow_detail_key;
use crate::queries::{Host, QueryClient};
use crate::store::{ArrowStore, StatusStore};

const APP: &str = "github.com/acme/game";
const STABLE: &str = "github.com/acme/game@stable";
const NIGHTLY: &str = "github.com/acme/game@nightly";
const OTHER_HOST: &str = "studio";
const ON_THE_STILL_CLOCK: Duration = Duration::from_secs(1);

fn path_of(namespace: &str) -> String {
    format!(
        "/v0/arrow/{}",
        crate::namespace::namespace_segment(namespace)
    )
}

fn detail(
    namespace: &str,
    name: &str,
) -> Value {
    json!({"namespace": namespace, "name": name, "state": "ready", "user_installed": true})
}

fn manifest(name: &str) -> Value {
    json!({
        "namespace": APP, "name": name, "tags": null, "variables": [], "targets": {},
        "manifest": {"name": name, "description": "A game"}
    })
}

fn serve(
    api: &FakeCoreApi,
    namespace: &str,
    name: &str,
) {
    let path = path_of(namespace);
    api.route(Method::Get, &path, detail(namespace, name));
    api.route(Method::Get, &format!("{path}/manifest"), manifest(name));
    api.route(
        Method::Get,
        &format!("{path}/readme"),
        json!({"readme": format!("# {name}")}),
    );
}

struct Rig {
    api: FakeCoreApi,
    reader: ArrowReader,
    read: Store<ReadArrow>,
}

impl Rig {
    fn new() -> Self {
        let api = FakeCoreApi::new();
        for (namespace, name) in [(APP, "Browsed"), (STABLE, "Stable"), (NIGHTLY, "Nightly")] {
            serve(&api, namespace, name);
        }
        let core: Arc<dyn CoreApi> = Arc::new(api.clone());
        let host = Host::new(core.clone(), Arc::default());
        host.enter(LOCAL_CONNECTION_ID);
        let reader = ArrowReader {
            api: core,
            host,
            arrows: ArrowStore::default(),
            queries: QueryClient::new(),
            status: StatusStore::default(),
        };
        reader.status.set_status(ConnectionStatus::Ready);
        Self {
            api,
            reader,
            read: Store::default(),
        }
    }

    fn keep(
        &self,
        namespaces: &[&str],
    ) {
        let records: Vec<ArrowCatalogRecord> = namespaces
            .iter()
            .map(|namespace| ArrowCatalogRecord {
                namespace: (*namespace).into(),
                ..ArrowCatalogRecord::default()
            })
            .collect();
        self.reader.arrows.set_catalog(&records);
    }

    fn follow(
        &self,
        asked: &str,
    ) -> JoinHandle<()> {
        let follow = self.reader.clone().follow(asked.into(), self.read.clone());
        tokio::spawn(follow)
    }

    async fn until(
        &self,
        wanted: impl Fn(&ReadArrow) -> bool,
    ) -> ReadArrow {
        let mut changes = self.read.subscribe();
        while !self.read.read(&wanted) {
            let next = timeout(ON_THE_STILL_CLOCK, changes.changed()).await;
            let last = || format!("nothing more is read after {:?}", self.read.snapshot());
            next.unwrap_or_else(|_| panic!("{}", last())).unwrap();
        }
        self.read.snapshot()
    }

    async fn until_readme(
        &self,
        readme: &str,
    ) -> ReadArrow {
        self.until(|read| {
            let detail = read.detail.as_ref();
            detail.and_then(|detail| detail.readme.as_deref()) == Some(readme)
        })
        .await
    }
}

#[tokio::test(start_paused = true)]
async fn the_page_reads_the_row_the_library_has_for_it() {
    let rig = Rig::new();
    let _following = rig.follow(APP);
    assert_eq!(rig.until_readme("# Browsed").await.identity, APP);
    rig.keep(&[STABLE]);
    assert_eq!(rig.until_readme("# Stable").await.identity, STABLE);
}

#[tokio::test(start_paused = true)]
async fn a_switched_arrow_is_followed_to_its_new_version() {
    let rig = Rig::new();
    rig.keep(&[STABLE]);
    let _following = rig.follow(STABLE);
    rig.until_readme("# Stable").await;
    rig.reader.arrows.follow_replacement(STABLE, NIGHTLY);
    rig.keep(&[NIGHTLY]);
    let read = rig.until_readme("# Nightly").await;
    assert_eq!(read.identity, NIGHTLY);
    assert_eq!(read.detail.unwrap().name, "Nightly");
}

#[tokio::test(start_paused = true)]
async fn another_host_is_read_from_the_start() {
    let rig = Rig::new();
    let _following = rig.follow(STABLE);
    rig.until_readme("# Stable").await;
    rig.api.set_active_host(OTHER_HOST);
    rig.api
        .route_error(Method::Get, &path_of(STABLE), 404, "no such arrow");
    rig.reader.host.enter(OTHER_HOST);
    let read = rig.until(|read| read.failure.is_some()).await;
    assert_eq!(
        read,
        ReadArrow {
            host: OTHER_HOST.into(),
            identity: STABLE.into(),
            detail: None,
            failure: Some(ReadFailure::NotFound),
        }
    );
}

#[tokio::test(start_paused = true)]
async fn what_was_read_stays_when_reading_again_fails() {
    let rig = Rig::new();
    let _following = rig.follow(STABLE);
    rig.until_readme("# Stable").await;
    rig.api
        .route_error(Method::Get, &path_of(STABLE), 500, "the disk is full");
    rig.reader.queries.invalidate(&arrow_detail_key(STABLE));
    let read = rig.until(|read| read.failure.is_some()).await;
    assert_eq!(
        read.failure,
        Some(ReadFailure::Refused("the disk is full".into()))
    );
    assert_eq!(read.detail.unwrap().readme.as_deref(), Some("# Stable"));
}

#[tokio::test(start_paused = true)]
async fn a_connection_that_comes_back_is_read_again() {
    let rig = Rig::new();
    rig.api
        .route_error(Method::Get, &path_of(STABLE), 500, "no answer");
    let _following = rig.follow(STABLE);
    rig.until(|read| read.failure.is_some()).await;
    rig.reader.status.set_status(ConnectionStatus::Disconnected);
    tokio::task::yield_now().await;
    serve(&rig.api, STABLE, "Stable");
    rig.reader.status.set_status(ConnectionStatus::Ready);
    assert_eq!(rig.until_readme("# Stable").await.failure, None);
}

#[tokio::test(start_paused = true)]
async fn the_manifest_is_shown_in_the_order_it_was_sent() {
    let rig = Rig::new();
    let text = fetch_manifest_text(&rig.api, STABLE).await.unwrap();
    assert_eq!(
        text,
        "{\n  \"name\": \"Stable\",\n  \"description\": \"A game\"\n}"
    );
}
