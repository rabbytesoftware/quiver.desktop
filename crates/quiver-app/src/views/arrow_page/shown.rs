use std::rc::Rc;

use quiver_platform::platform_key;
use quiver_state::arrow_details::live::with_live;
use quiver_state::arrow_details::page::{ArrowPage, PageInput};
use quiver_state::arrow_details::reading::{ReadArrow, ReadFailure};
use quiver_state::domain::{ArrowDetail, ConnectionKind};

use crate::model::AppModel;

#[derive(PartialEq)]
pub(super) struct Shown {
    pub(super) detail: Option<Rc<ArrowDetail>>,
    pub(super) page: Option<Rc<ArrowPage>>,
    pub(super) failure: Option<ReadFailure>,
}

fn other_host(model: &AppModel) -> Option<String> {
    let connections = model.services.connections.snapshot();
    let active = connections.active()?;
    (active.kind == ConnectionKind::Remote).then(|| active.name.clone())
}

fn page_of(
    detail: &ArrowDetail,
    platform: &str,
    model: &AppModel,
) -> ArrowPage {
    let services = &model.services;
    let host = services.host.id();
    let tries = services.starts.tries();
    ArrowPage::of(
        &PageInput {
            detail,
            entries: &services.arrows.entries(),
            downloads: &services.downloads.of(&host),
            platform,
            other_host: other_host(model).as_deref(),
            failed_try: tries.failed(&host, &detail.namespace).as_ref(),
            closed_runs: &tries.closed_runs_of(&host, &detail.namespace),
        },
        &model.translator,
    )
}

impl Shown {
    pub(super) fn nothing() -> Self {
        Self {
            detail: None,
            page: None,
            failure: None,
        }
    }

    fn of_first_launch(model: &AppModel) -> Self {
        let now = model.first_launch;
        let detail = now.detail(&model.translator);
        let read = page_of(&detail, &platform_key(), model);
        let page = ArrowPage {
            row: now.action_row(&model.translator),
            meta: now.meta_row(read.meta),
            ..read
        };
        Self {
            page: Some(Rc::new(page)),
            detail: Some(Rc::new(detail)),
            failure: None,
        }
    }

    pub(super) fn of(
        read: &ReadArrow,
        model: &AppModel,
    ) -> Self {
        if !model.first_launch.is_over() {
            return Self::of_first_launch(model);
        }
        let services = &model.services;
        let is_of_the_host = read.host == services.host.id();
        let Some(detail) = read.detail.clone().filter(|_| is_of_the_host) else {
            return Self {
                failure: read.failure.filter(|_| is_of_the_host),
                ..Self::nothing()
            };
        };
        let entry = services.arrows.entry(&detail.namespace);
        let detail = with_live(detail, entry.as_ref());
        let platform = services.host.platform().unwrap_or_default();
        Self {
            page: Some(Rc::new(page_of(&detail, &platform, model))),
            detail: Some(Rc::new(detail)),
            failure: None,
        }
    }
}
