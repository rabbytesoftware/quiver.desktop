use super::*;

pub(super) struct Rig {
    pub(super) api: FakeCoreApi,
    pub(super) arrows: ArrowStore,
    pub(super) downloads: DownloadStore,
    pub(super) saved: SavedSettings,
    pub(super) host: Host,
    pub(super) starts: Starts,
    pub(super) release: FakeRelease,
}

pub(super) fn rig() -> Rig {
    rig_with(in_memory_settings())
}

pub(super) fn rig_with(saved: SavedSettings) -> Rig {
    rig_with_limits(saved, KeychainLimits::default())
}

pub(super) fn rig_with_limits(
    saved: SavedSettings,
    limits: KeychainLimits,
) -> Rig {
    let api = FakeCoreApi::with_examples().unwrap();
    api.route(Method::Get, &format!("{PATH}/manifest"), manifest());
    for method in ["install", "execute", "stop", "backup", "uninstall"] {
        api.route_status(Method::Post, &format!("{RUN}/{method}"), 202, None);
    }
    api.route_status(Method::Post, PATH, 201, None);
    let core: Arc<dyn CoreApi> = Arc::new(api.clone());
    let host = Host::new(core.clone());
    let release = FakeRelease::default();
    let arrows = ArrowStore::default();
    let downloads = DownloadStore::default();
    let starts = Starts::new(StartsDeps {
        api: core,
        host: host.clone(),
        arrows: arrows.clone(),
        downloads: downloads.clone(),
        saved: saved.clone(),
        queries: QueryClient::new(),
        release: Arc::new(release.clone()),
        limits,
    });
    Rig {
        api,
        arrows,
        downloads,
        saved,
        host,
        starts,
        release,
    }
}

impl Rig {
    pub(super) async fn save(
        &self,
        arrow: &str,
        variable: &ArrowVariable,
        value: &str,
    ) {
        self.saved
            .start_saving(LOCAL_CONNECTION_ID, arrow)
            .save(variable, value)
            .await
            .unwrap();
    }

    pub(super) async fn ask(
        &self,
        action: Action,
    ) -> StartAnswer {
        let request = StartRequest::new(LOCAL_CONNECTION_ID, GAME, action);
        self.starts.start(&request).await.unwrap()
    }

    pub(super) async fn agree(
        &self,
        action: Action,
        permissions: Vec<ConsentPermission>,
    ) -> StartAnswer {
        let request = StartRequest {
            allowed: permissions,
            ..StartRequest::new(LOCAL_CONNECTION_ID, GAME, action)
        };
        self.starts.start(&request).await.unwrap()
    }

    pub(super) fn posts(&self) -> Vec<(String, Option<Value>)> {
        self.api
            .calls()
            .into_iter()
            .filter(|call| call.method == Method::Post)
            .map(|call| (call.path, call.body))
            .collect()
    }

    pub(super) fn change_detail(
        &self,
        change: impl FnOnce(&mut Value),
    ) {
        let mut detail: Value = serde_json::from_str(ARROW_DETAIL).unwrap();
        change(&mut detail);
        self.api.route(Method::Get, PATH, detail);
    }

    pub(super) fn starts_with(
        &self,
        command: &str,
    ) {
        let manifest = manifest_starting_with(command);
        self.api
            .route(Method::Get, &format!("{PATH}/manifest"), manifest);
    }

    pub(super) fn is_not_installed(&self) {
        self.change_detail(|detail| {
            detail["state"] = json!("absent");
            detail["user_installed"] = json!(true);
            for field in ["installed_at", "active_run", "last_return"] {
                detail[field] = Value::Null;
            }
        });
    }

    pub(super) fn in_library(
        &self,
        state: ArrowState,
    ) {
        let record = ArrowCatalogRecord {
            namespace: GAME.into(),
            name: "Game".into(),
            ..ArrowCatalogRecord::default()
        };
        self.arrows.set_catalog(&[record]);
        self.becomes(state);
    }

    pub(super) fn becomes(
        &self,
        state: ArrowState,
    ) {
        self.arrows.apply_runtime_update(RuntimeUpdate {
            namespace: GAME.into(),
            state,
            ..RuntimeUpdate::default()
        });
    }
}
