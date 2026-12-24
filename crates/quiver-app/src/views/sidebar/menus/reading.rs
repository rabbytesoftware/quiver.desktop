use std::future::Future;
use std::time::Duration;

use quiver_state::domain::{ArrowDetail, ArrowEntry};
use quiver_state::queries::arrow::fetch_arrow_detail;

use crate::model::AppModel;
use crate::views::arrow_details::demo;

const LONGEST_WAIT: Duration = Duration::from_secs(2);

pub(super) fn read_detail(
    model: &AppModel,
    entry: &ArrowEntry,
) -> impl Future<Output = Option<ArrowDetail>> {
    let demo = model.demo.then(|| demo::detail(entry));
    let (api, namespace) = (model.services.api.clone(), entry.namespace.clone());
    let reading = model.handle().spawn(async move {
        if demo.is_some() {
            return demo;
        }
        let detail = fetch_arrow_detail(api.as_ref(), &namespace);
        match tokio::time::timeout(LONGEST_WAIT, detail).await {
            Ok(Ok(detail)) => Some(detail),
            Ok(Err(error)) => {
                log::warn!("the menu of {namespace} has no methods: {error}");
                None
            }
            Err(_) => {
                log::warn!("the menu of {namespace} has no methods: no answer in time");
                None
            }
        }
    });
    async move { reading.await.ok().flatten() }
}
