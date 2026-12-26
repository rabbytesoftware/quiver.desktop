use crate::core_api::CoreApi;
use crate::domain::{ArrowChannel, ArrowDependency, ArrowDetail};
use crate::queries::arrow::{fetch_channels, fetch_dependencies, fetch_dependents, fetch_readme};
use crate::Result;

#[derive(Debug, Default)]
pub(super) struct SlowParts {
    readme: Option<Option<String>>,
    channels: Option<Vec<ArrowChannel>>,
    dependencies: Option<Vec<ArrowDependency>>,
    dependents: Option<Vec<String>>,
}

fn told<T>(
    part: &str,
    read: Result<T>,
) -> Option<T> {
    read.inspect_err(|err| {
        let reason = err.without_what_core_said();
        log::warn!("arrow page: {part} could not be read: {reason}");
    })
    .ok()
}

impl SlowParts {
    pub(super) fn of(detail: ArrowDetail) -> Self {
        Self {
            readme: Some(detail.readme),
            channels: Some(detail.channels),
            dependencies: Some(detail.dependencies),
            dependents: Some(detail.dependents),
        }
    }

    pub(super) async fn read(
        api: &dyn CoreApi,
        namespace: &str,
    ) -> Self {
        let (readme, channels, dependencies, dependents) = tokio::join!(
            fetch_readme(api, namespace),
            fetch_channels(api, namespace),
            fetch_dependencies(api, namespace),
            fetch_dependents(api, namespace),
        );
        Self {
            readme: told("its readme", readme),
            channels: told("its channels", channels),
            dependencies: told("what it needs", dependencies),
            dependents: told("what needs it", dependents),
        }
    }

    pub(super) fn laid_over(
        self,
        detail: ArrowDetail,
    ) -> ArrowDetail {
        ArrowDetail {
            readme: self.readme.unwrap_or(detail.readme),
            channels: self.channels.unwrap_or(detail.channels),
            dependencies: self.dependencies.unwrap_or(detail.dependencies),
            dependents: self.dependents.unwrap_or(detail.dependents),
            ..detail
        }
    }
}
