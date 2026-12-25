use quiver_state::domain::{ArrowDetail, ArrowEntry, AvailableVersion, LOCAL_CONNECTION_ID};
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_state::settings::QuiverPart;

use super::CoreAnswer;
use crate::demo::arrow::detail;

const INSTALLED: &str = "stable-26.12";
const AHEAD: &str = "stable-27.1";

pub fn own_rows(answer: CoreAnswer) -> Vec<ArrowCatalogRecord> {
    if !matches!(answer, CoreAnswer::Current | CoreAnswer::Outdated) {
        return Vec::new();
    }
    QuiverPart::ALL.map(record).into()
}

fn record(part: QuiverPart) -> ArrowCatalogRecord {
    let name = match part {
        QuiverPart::Desktop => "Quiver Desktop",
        QuiverPart::Core => "Quiver Core",
    };
    ArrowCatalogRecord {
        connection_id: LOCAL_CONNECTION_ID.into(),
        namespace: part.namespace().into(),
        name: name.into(),
        version: INSTALLED.into(),
        ..ArrowCatalogRecord::default()
    }
}

pub fn read_own(
    entry: &ArrowEntry,
    answer: CoreAnswer,
) -> Option<ArrowDetail> {
    let is_outdated = match answer {
        CoreAnswer::Current => false,
        CoreAnswer::Outdated => true,
        CoreAnswer::Usual | CoreAnswer::Changed | CoreAnswer::Failed | CoreAnswer::Waiting => {
            return None;
        }
    };
    Some(ArrowDetail {
        available: is_outdated.then(|| AvailableVersion {
            reference: AHEAD.into(),
            commit: String::new(),
        }),
        outdated: is_outdated,
        ..detail(entry)
    })
}
