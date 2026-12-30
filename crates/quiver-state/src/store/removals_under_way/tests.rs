use crate::arrow_details::removal::Removal;
use crate::domain::{ArrowState, LastReturn, Outcome, RuntimeUpdate};
use crate::persistence::entity_cache::tests::rec;
use crate::persistence::ArrowCatalogRecord;
use crate::store::ArrowStore;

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
            method: "_uninstall".into(),
            ..LastReturn::default()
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
fn a_row_that_waits_for_its_state_ends_no_uninstall() {
    let store = ArrowStore::default();
    store.set_catalog(&[record(GAME)]);
    store.begin_removal(GAME, Removal::Uninstall).unwrap();
    store.set_catalog(&[record(GAME)]);
    assert!(store.is_being_removed(GAME));
    store.apply_runtime_update(update(GAME, ArrowState::Absent));
    assert!(!store.is_being_removed(GAME));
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
        assert_eq!(store.entry(GAME).map(|row| row.state), Some(shown));
        assert!(!store.is_being_removed(GAME));
    }
}
