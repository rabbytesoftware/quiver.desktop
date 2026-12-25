use quiver_state::domain::{
    ArrowDetail, ArrowOrigin, ArrowState, InferenceConfidence, SearchEntry,
};
use quiver_state::namespace::{at_version, bare_namespace};

use super::{media, never_installed};
use crate::demo::{extensions, popular};

const WARNINGS: [&str; 2] = ["assumed_arch", "unpinned_rolling_tag"];
const AUTO_MADE: &str = "github.com/sparkdev/mise";

pub fn detail(namespace: &str) -> Option<ArrowDetail> {
    let bare = bare_namespace(namespace);
    let known = popular::arrows().into_iter().chain(extensions::pool());
    let found = known.into_iter().find(|entry| entry.namespace == bare)?;
    Some(detail_of(&found))
}

fn detail_of(found: &SearchEntry) -> ArrowDetail {
    let version = found.versions.last().map_or("", String::as_str);
    let mut detail = ArrowDetail {
        namespace: at_version(&found.namespace, version),
        extends: found.extends.clone(),
        media: media(found.icon.clone(), found.banner.clone()),
        ..never_installed(&found.name, &found.description, &found.tags)
    };
    detail.resolved_ref = version.into();
    detail.state = ArrowState::Absent;
    if found.namespace == AUTO_MADE {
        detail.origin = Some(ArrowOrigin::Inferred);
        detail.confidence = Some(InferenceConfidence::Medium);
        detail.warnings = WARNINGS.map(String::from).to_vec();
    }
    detail
}
