use std::sync::atomic::{AtomicUsize, Ordering};

use std::sync::Arc;

use super::{ArrowStore, CatalogStatus};
use crate::arrow_details::removal::Removal;
use crate::domain::{ActiveRun, ArrowOrigin, InferenceConfidence, LastReturn, Outcome};
use crate::domain::{ArrowState, RuntimeUpdate};
use crate::persistence::entity_cache::tests::rec;
use crate::persistence::ArrowCatalogRecord;

fn record(ns: &str) -> ArrowCatalogRecord {
    rec("local", ns)
}

fn update(
    ns: &str,
    state: ArrowState,
) -> RuntimeUpdate {
    RuntimeUpdate {
        namespace: ns.into(),
        state,
        active_run: None,
        last_return: None,
        ..RuntimeUpdate::default()
    }
}

fn state_of(
    store: &ArrowStore,
    ns: &str,
) -> Option<ArrowState> {
    store.entry(ns).map(|e| e.state)
}

fn run(method: &str) -> ActiveRun {
    ActiveRun {
        method: method.into(),
        pid: None,
        variables: Default::default(),
        steps: vec![],
        surface: None,
    }
}

fn success(method: &str) -> LastReturn {
    LastReturn {
        method: method.into(),
        outcome: Outcome::Success,
        ..LastReturn::default()
    }
}

#[test]
fn refresh_goes_through_the_installed_hook_and_is_a_noop_before_one() {
    let store = ArrowStore::default();
    store.refresh_catalog();
    let n = Arc::new(AtomicUsize::new(0));
    let counter = n.clone();
    store.set_catalog_refresh(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    store.refresh_catalog();
    assert_eq!(n.load(Ordering::SeqCst), 1);
}

#[test]
fn projects_catalog_records_with_neutral_runtime_state() {
    let store = ArrowStore::default();
    store.set_catalog(&[record("a@1")]);
    let e = store.entry("a@1").unwrap();
    assert_eq!(e.state, ArrowState::Absent);
    assert!(e.active_run.is_none());
}

#[test]
fn an_arrow_is_called_by_the_name_of_its_row_with_and_without_a_version() {
    let store = ArrowStore::default();
    let named = |namespace: &str, name: &str| ArrowCatalogRecord {
        name: name.into(),
        ..record(namespace)
    };
    store.set_catalog(&[
        named("github.com/a/game@stable", "The Game"),
        named("github.com/a/tool@nightly", "The Tool"),
    ]);
    for (namespace, expected) in [
        ("github.com/a/game@stable", "The Game"),
        ("github.com/a/game", "The Game"),
        ("github.com/a/tool", "The Tool"),
        ("github.com/a/game@nightly", "game"),
        ("github.com/a/other", "other"),
    ] {
        assert_eq!(store.name_of(namespace), expected, "{namespace}");
    }
}

#[test]
fn preserves_the_overlay_for_arrows_still_present_across_a_reseed() {
    let store = ArrowStore::default();
    let rec = record("a@1");
    store.set_catalog(std::slice::from_ref(&rec));
    store.apply_runtime_update(RuntimeUpdate {
        active_run: Some(run("execute")),
        last_return: Some(success("install")),
        ..update("a@1", ArrowState::Running)
    });
    store.set_catalog(&[rec]);
    let e = store.entry("a@1").unwrap();
    assert_eq!(e.state, ArrowState::Running);
    assert_eq!(e.active_run.unwrap().method, "execute");
    assert_eq!(e.last_return.unwrap().outcome, Outcome::Success);
}

#[test]
fn a_namespace_does_not_inherit_its_overlay_after_leaving_and_rejoining() {
    let store = ArrowStore::default();
    let rec = record("a@1");
    store.set_catalog(std::slice::from_ref(&rec));
    store.apply_runtime_update(update("a@1", ArrowState::Running));
    store.set_catalog(&[record("b@1")]);
    store.set_catalog(&[rec, record("b@1")]);
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Absent));
}

#[test]
fn carries_origin_and_confidence_and_leaves_old_records_without_one() {
    let store = ArrowStore::default();
    store.set_catalog(&[ArrowCatalogRecord {
        origin: Some(ArrowOrigin::Inferred),
        confidence: Some(InferenceConfidence::High),
        ..record("a@1")
    }]);
    let e = store.entry("a@1").unwrap();
    assert_eq!(
        (e.origin, e.confidence),
        (Some(ArrowOrigin::Inferred), Some(InferenceConfidence::High))
    );
    store.set_catalog(&[record("b@1")]);
    assert_eq!(store.entry("b@1").unwrap().origin, None);
}

#[test]
fn overlays_runtime_state_without_touching_catalog_fields() {
    let store = ArrowStore::default();
    store.set_catalog(&[ArrowCatalogRecord {
        name: "nice name".into(),
        icon: Some("i".into()),
        ..record("a@1")
    }]);
    store.apply_runtime_update(update("a@1", ArrowState::Running));
    let e = store.entry("a@1").unwrap();
    assert_eq!(
        (e.state, e.name.as_str(), e.icon.as_deref()),
        (ArrowState::Running, "nice name", Some("i"))
    );
}

#[test]
fn preserves_the_last_outcome_when_a_later_frame_omits_it_including_across_set_catalog() {
    let store = ArrowStore::default();
    let rec = record("a@1");
    store.set_catalog(std::slice::from_ref(&rec));
    store.apply_runtime_update(RuntimeUpdate {
        last_return: Some(success("install")),
        ..update("a@1", ArrowState::Ready)
    });
    store.apply_runtime_update(update("a@1", ArrowState::Running));
    assert_eq!(
        store.entry("a@1").unwrap().last_return.unwrap().outcome,
        Outcome::Success
    );
    store.set_catalog(&[rec]);
    assert_eq!(
        store.entry("a@1").unwrap().last_return.unwrap().outcome,
        Outcome::Success
    );
}

#[test]
fn rows_shown_before_a_complete_read_never_make_the_library_ready() {
    let store = ArrowStore::default();
    store.show_rows(&[record("a@1")]);
    assert_eq!(store.catalog(), CatalogStatus::Loading);
    store.set_catalog_error();
    store.show_rows(&[record("a@1"), record("b@1")]);
    assert_eq!(store.catalog(), CatalogStatus::Error);
    assert_eq!(store.entries().len(), 2);
    store.set_catalog(&[record("a@1")]);
    store.show_rows(&[record("a@1"), record("b@1")]);
    assert_eq!(store.catalog(), CatalogStatus::Ready);
}

#[test]
fn catalog_status_walks_loading_ready_error_and_back() {
    let store = ArrowStore::default();
    assert_eq!(
        store.catalog(),
        CatalogStatus::Loading,
        "a cold rail never claims the library is empty"
    );
    store.set_catalog(&[]);
    assert_eq!(store.catalog(), CatalogStatus::Ready);
    store.reset();
    assert_eq!(store.catalog(), CatalogStatus::Loading);
    store.set_catalog_error();
    assert_eq!(store.catalog(), CatalogStatus::Error);
    store.set_catalog(&[]);
    assert_eq!(
        store.catalog(),
        CatalogStatus::Ready,
        "a later successful seed clears the error"
    );
}

#[test]
fn buffers_an_update_that_arrives_before_its_catalog_entry() {
    let store = ArrowStore::default();
    store.apply_runtime_update(update("a@1", ArrowState::Ready));
    assert!(store.entries().is_empty());
    store.set_catalog(&[record("a@1")]);
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Ready));
}

#[test]
fn buffers_the_full_overlay_not_just_the_state() {
    let store = ArrowStore::default();
    store.apply_runtime_update(RuntimeUpdate {
        active_run: Some(run("execute")),
        last_return: Some(success("install")),
        ..update("a@1", ArrowState::Running)
    });
    store.set_catalog(&[record("a@1")]);
    let e = store.entry("a@1").unwrap();
    assert_eq!(e.active_run.unwrap().method, "execute");
    assert_eq!(e.last_return.unwrap().method, "install");
}

#[test]
fn a_drained_buffered_update_counts_as_live_so_a_same_batch_seed_cannot_clobber_it() {
    let store = ArrowStore::default();
    store.apply_runtime_update(update("a@1", ArrowState::Running));
    store.set_catalog(&[record("a@1")]);
    store.seed_initial_state(update("a@1", ArrowState::Ready));
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Running));
}

#[test]
fn a_buffered_update_does_not_leak_past_reset() {
    let store = ArrowStore::default();
    store.apply_runtime_update(update("a@1", ArrowState::Running));
    store.reset();
    store.set_catalog(&[record("a@1")]);
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Absent));
}

#[test]
fn caps_the_pending_buffer_dropping_the_oldest() {
    let store = ArrowStore::default();
    for i in 0..300 {
        store.apply_runtime_update(update(&format!("dep@{i}"), ArrowState::Ready));
    }
    store.set_catalog(&[record("dep@299")]);
    assert_eq!(
        state_of(&store, "dep@299"),
        Some(ArrowState::Ready),
        "the newest survives"
    );
    store.set_catalog(&[record("dep@299"), record("dep@0")]);
    assert_eq!(
        state_of(&store, "dep@0"),
        Some(ArrowState::Absent),
        "the oldest was evicted"
    );
}

#[test]
fn ignores_a_runtime_update_for_an_unknown_arrow() {
    let store = ArrowStore::default();
    store.apply_runtime_update(update("ghost@1", ArrowState::Running));
    assert!(store.entries().is_empty());
}

#[test]
fn seed_paints_when_no_overlay_exists_and_yields_to_a_live_frame() {
    let store = ArrowStore::default();
    store.set_catalog(&[record("a@1")]);
    store.seed_initial_state(update("a@1", ArrowState::Running));
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Running));
    store.apply_runtime_update(update("a@1", ArrowState::Stopping));
    store.seed_initial_state(update("a@1", ArrowState::Ready));
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Stopping));
}

#[test]
fn ignores_a_seed_for_an_unknown_arrow_and_lets_a_newer_seed_overwrite_an_older_one() {
    let store = ArrowStore::default();
    store.seed_initial_state(update("ghost@1", ArrowState::Running));
    assert!(store.entries().is_empty());
    store.set_catalog(&[record("a@1")]);
    store.seed_initial_state(update("a@1", ArrowState::Ready));
    store.seed_initial_state(update("a@1", ArrowState::Running));
    assert_eq!(state_of(&store, "a@1"), Some(ArrowState::Running));
}

#[test]
fn a_seeded_outcome_survives_a_later_seed_and_a_reseed() {
    let store = ArrowStore::default();
    let rec = record("a@1");
    store.set_catalog(std::slice::from_ref(&rec));
    store.seed_initial_state(RuntimeUpdate {
        last_return: Some(success("install")),
        ..update("a@1", ArrowState::Ready)
    });
    store.seed_initial_state(update("a@1", ArrowState::Running));
    assert_eq!(
        store.entry("a@1").unwrap().last_return.unwrap().outcome,
        Outcome::Success
    );
    store.set_catalog(&[rec]);
    assert_eq!(
        store.entry("a@1").unwrap().last_return.unwrap().outcome,
        Outcome::Success
    );
}

#[test]
fn reset_clears_the_projection_and_keeps_catalog_order() {
    let store = ArrowStore::default();
    store.set_catalog(&[record("b@1"), record("a@1")]);
    assert_eq!(
        store
            .entries()
            .iter()
            .map(|e| e.namespace.as_str())
            .collect::<Vec<_>>(),
        vec!["b@1", "a@1"]
    );
    store.reset();
    assert!(store.entries().is_empty());
}

#[test]
fn a_run_beside_the_arrow_shows_and_its_return_stays_after_it_ends() {
    let store = ArrowStore::default();
    store.set_catalog(&[record("a@1")]);
    store.apply_runtime_update(RuntimeUpdate {
        side_run: Some(run("backup")),
        ..update("a@1", ArrowState::Running)
    });
    assert_eq!(store.entry("a@1").unwrap().side_run, Some(run("backup")));
    store.apply_runtime_update(RuntimeUpdate {
        last_side_return: Some(success("backup")),
        ..update("a@1", ArrowState::Running)
    });
    store.apply_runtime_update(update("a@1", ArrowState::Running));
    let entry = store.entry("a@1").unwrap();
    assert_eq!(
        (entry.side_run, entry.last_side_return),
        (None, Some(success("backup")))
    );
}

#[test]
fn a_row_that_replaces_another_keeps_its_state_and_can_be_found_from_the_old_name() {
    let store = ArrowStore::default();
    store.set_catalog(&[record("a@stable")]);
    store.apply_runtime_update(update("a@stable", ArrowState::Ready));
    store.follow_replacement("a@stable", "a@nightly");
    store.set_catalog(&[record("a@nightly")]);
    assert_eq!(state_of(&store, "a@nightly"), Some(ArrowState::Ready));
    assert_eq!(store.successor("a@stable").as_deref(), Some("a@nightly"));

    store.follow_replacement("a@nightly", "a@stable");
    assert_eq!(store.successor("a@stable"), None);
    assert_eq!(store.successor("a@nightly").as_deref(), Some("a@stable"));
}

#[test]
fn a_state_that_came_before_the_new_row_wins_over_the_old_rows() {
    let store = ArrowStore::default();
    store.set_catalog(&[record("a@stable")]);
    store.apply_runtime_update(update("a@stable", ArrowState::Updating));
    store.apply_runtime_update(update("a@nightly", ArrowState::Ready));
    store.follow_replacement("a@stable", "a@nightly");
    store.set_catalog(&[record("a@nightly")]);
    assert_eq!(state_of(&store, "a@nightly"), Some(ArrowState::Ready));
}

const GAME: &str = "a@v1";

fn library_with_the_game() -> ArrowStore {
    let store = ArrowStore::default();
    store.set_catalog(&[record(GAME)]);
    store.apply_runtime_update(update(GAME, ArrowState::Ready));
    store
}

fn uninstall_failed() -> RuntimeUpdate {
    RuntimeUpdate {
        last_return: Some(LastReturn {
            outcome: Outcome::Failed,
            ..success("_uninstall")
        }),
        ..update(GAME, ArrowState::Ready)
    }
}

#[test]
fn an_uninstall_is_under_way_until_the_row_says_so_in_either_order() {
    for told in [
        update(GAME, ArrowState::Uninstalling),
        update(GAME, ArrowState::Absent),
        uninstall_failed(),
    ] {
        for is_answered_first in [true, false] {
            let store = library_with_the_game();
            let number = store.begin_removal(GAME, Removal::Uninstall).unwrap();
            assert_eq!(store.begin_removal(GAME, Removal::Uninstall), None);
            if is_answered_first {
                store.removal_accepted(number);
            }
            store.apply_runtime_update(update(GAME, ArrowState::Ready));
            assert!(store.is_being_removed(GAME), "{told:?}");
            store.apply_runtime_update(told.clone());
            assert!(!store.is_being_removed(GAME), "{told:?}");
        }
    }
}

#[test]
fn a_refusal_ends_only_the_removal_it_answers() {
    let store = library_with_the_game();
    let refused = store.begin_removal(GAME, Removal::Uninstall).unwrap();
    store.removal_refused(refused);
    assert!(!store.is_being_removed(GAME));
    store.begin_removal(GAME, Removal::Uninstall).unwrap();
    store.removal_refused(refused);
    store.removal_accepted(refused);
    assert!(store.is_being_removed(GAME));
}

#[test]
fn an_arrow_leaves_the_library_with_its_row() {
    let store = library_with_the_game();
    let number = store.begin_removal(GAME, Removal::RemoveFromLibrary);
    store.removal_accepted(number.unwrap());
    store.apply_runtime_update(update(GAME, ArrowState::Absent));
    assert!(store.is_being_removed(GAME));
    store.set_catalog(&[record("b")]);
    assert!(!store.is_being_removed(GAME));
}

#[test]
fn without_a_row_the_answer_is_the_end() {
    let store = library_with_the_game();
    let number = store.begin_removal("b", Removal::RemoveFromLibrary);
    store.set_catalog(&[record(GAME)]);
    assert!(store.is_being_removed("b"));
    store.removal_accepted(number.unwrap());
    assert!(!store.is_being_removed("b"));
}

#[test]
fn a_reset_and_a_new_connection_end_every_removal() {
    for ends in [
        ArrowStore::reset,
        ArrowStore::forget_live_state,
        ArrowStore::forget_removals,
    ] {
        let store = library_with_the_game();
        let before = store.begin_removal(GAME, Removal::Uninstall).unwrap();
        ends(&store);
        assert!(!store.is_being_removed(GAME));
        let after = store.begin_removal(GAME, Removal::Uninstall);
        assert_eq!(after, Some(before + 1), "a late answer finds its own");
    }
}

fn accepted(
    store: &ArrowStore,
    removal: Removal,
) -> u64 {
    let read_before = store.begin_read();
    let number = store.begin_removal(GAME, removal).unwrap();
    store.removal_accepted(number);
    read_before
}

#[test]
fn a_removal_ends_with_the_read_after_the_answer_when_the_row_says_nothing() {
    type End = fn(&ArrowStore, u64);
    let answered: End = |store, read| store.answer_read("local", read);
    let failed: End = |store, _| store.set_catalog_error();
    for removal in [Removal::Uninstall, Removal::RemoveFromLibrary] {
        for ends in [answered, failed] {
            let store = library_with_the_game();
            let read_before = accepted(&store, removal);
            ends(&store, read_before);
            assert!(store.is_being_removed(GAME), "it asked before the answer");
            let read_after = store.begin_read();
            store.set_catalog(&[record(GAME)]);
            assert!(store.is_being_removed(GAME));
            ends(&store, read_after);
            assert!(!store.is_being_removed(GAME), "{removal:?}");
        }
    }
}

#[test]
fn a_failure_like_the_one_before_ends_with_the_read_and_another_run_at_once() {
    for (run, is_told) in [("first", false), ("second", true)] {
        let failed_in = |run: &str| {
            let mut update = uninstall_failed();
            let last = update.last_return.as_mut().unwrap();
            last.execution_id = Some(run.into());
            update
        };
        let store = library_with_the_game();
        store.apply_runtime_update(failed_in("first"));
        accepted(&store, Removal::Uninstall);
        store.apply_runtime_update(failed_in(run));
        assert_eq!(store.is_being_removed(GAME), !is_told, "{run}");
        store.answer_read("local", store.begin_read());
        assert!(!store.is_being_removed(GAME), "{run}");
    }
}

#[test]
fn a_read_that_finds_the_uninstall_shows_it_in_the_row_unless_a_frame_came_since() {
    for (has_frame, shown) in [(false, ArrowState::Uninstalling), (true, ArrowState::Ready)] {
        let store = library_with_the_game();
        accepted(&store, Removal::Uninstall);
        if has_frame {
            store.apply_runtime_update(update(GAME, ArrowState::Ready));
        }
        let read = store.begin_read();
        store.seed_initial_state(update(GAME, ArrowState::Uninstalling));
        store.answer_read("local", read);
        assert_eq!(state_of(&store, GAME), Some(shown));
        assert!(!store.is_being_removed(GAME));
    }
}
