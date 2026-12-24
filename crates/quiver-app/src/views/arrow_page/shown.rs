use quiver_state::arrow_details::live::with_live;
use quiver_state::arrow_details::page::{ArrowPage, PageInput};
use quiver_state::arrow_details::reading::{ReadArrow, ReadFailure};
use quiver_state::domain::ArrowDetail;

use crate::model::AppModel;

#[derive(Default, PartialEq)]
pub(super) struct Shown {
    pub(super) detail: Option<ArrowDetail>,
    pub(super) page: Option<ArrowPage>,
    pub(super) failure: Option<ReadFailure>,
}

fn page_of(
    detail: &ArrowDetail,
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
            platform: &services.host.platform().unwrap_or_default(),
            failed_try: tries.failed(&host, &detail.namespace).as_ref(),
            closed_run: tries.closed_run(&host, &detail.namespace).as_ref(),
        },
        &model.translator,
    )
}

impl Shown {
    pub(super) fn of(
        read: &ReadArrow,
        model: &AppModel,
    ) -> Self {
        let services = &model.services;
        if read.host != services.host.id() {
            return Self::default();
        }
        let Some(detail) = read.detail.clone() else {
            return Self {
                failure: read.failure.clone(),
                ..Self::default()
            };
        };
        let entry = services.arrows.entry(&detail.namespace);
        let detail = with_live(detail, entry.as_ref());
        Self {
            page: Some(page_of(&detail, model)),
            detail: Some(detail),
            failure: None,
        }
    }
}
