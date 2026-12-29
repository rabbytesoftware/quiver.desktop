use crate::domain::{ArrowEntry, ArrowState, LastReturn, RuntimeUpdate};
use crate::persistence::ArrowCatalogRecord;

const NEUTRAL_STATE: ArrowState = ArrowState::Absent;

pub fn rows_without_state(records: &[ArrowCatalogRecord]) -> Vec<ArrowEntry> {
    let rows = records.iter().map(|record| to_entry(record, None));
    rows.collect()
}

pub(super) fn to_entry(
    record: &ArrowCatalogRecord,
    overlay: Option<&RuntimeUpdate>,
) -> ArrowEntry {
    ArrowEntry {
        namespace: record.namespace.clone(),
        name: record.name.clone(),
        description: record.description.clone(),
        tags: record.tags.clone(),
        icon: record.icon.clone(),
        banner: record.banner.clone(),
        version: record.version.clone(),
        state: overlay.map_or(NEUTRAL_STATE, |o| o.state),
        awaits_state: overlay.is_none(),
        active_run: overlay.and_then(|o| o.active_run.clone()),
        last_return: overlay.and_then(|o| o.last_return.clone()),
        beside_run: overlay.and_then(|o| o.beside_run.clone()),
        last_beside_return: overlay.and_then(|o| o.last_beside_return.clone()),
        last_used_at: record.last_used_at.clone(),
        origin: record.origin,
        confidence: record.confidence,
        host_confidence: record.host_confidence,
        extends: record.extends.clone(),
        accepts: record.accepts.clone(),
        parent: record.parent.clone(),
        compatible_os: record.compatible_os.clone(),
        stars: record.stars,
        startable: record.startable(),
    }
}

fn ended_beside<'a>(
    existing: &ArrowEntry,
    update: &'a RuntimeUpdate,
) -> Option<&'a LastReturn> {
    let run = existing.beside_run.as_ref()?;
    let last = update.last_return.as_ref()?;
    let known = existing.last_return.as_ref();
    let is_its_end = last.method == run.method
        && known.is_none_or(|known| known.execution_id != last.execution_id);
    (update.beside_run.is_none() && is_its_end).then_some(last)
}

pub(super) fn resolve_overlay(
    existing: &ArrowEntry,
    update: &RuntimeUpdate,
) -> RuntimeUpdate {
    RuntimeUpdate {
        namespace: update.namespace.clone(),
        state: update.state,
        active_run: update.active_run.clone(),
        last_return: update
            .last_return
            .clone()
            .or_else(|| existing.last_return.clone()),
        beside_run: update.beside_run.clone(),
        last_beside_return: ended_beside(existing, update)
            .or(existing.last_beside_return.as_ref())
            .cloned(),
    }
}

pub(super) fn patch_overlay(
    existing: &mut ArrowEntry,
    overlay: &RuntimeUpdate,
) {
    existing.state = overlay.state;
    existing.awaits_state = false;
    existing.active_run = overlay.active_run.clone();
    existing.last_return = overlay.last_return.clone();
    existing.beside_run = overlay.beside_run.clone();
    existing.last_beside_return = overlay.last_beside_return.clone();
}
