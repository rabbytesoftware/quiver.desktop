use super::super::narrow::Selection;
use super::super::relevance::fixtures::entry;
use super::super::sort::SortKey;
use super::*;
use crate::domain::ArrowState;
use crate::domain::DiscoveryProvider;
use crate::i18n::Translator;
use crate::library::fixtures::entry as kept;
use crate::library::LibraryArrow;
use crate::search::AppPage;
use crate::tile::{AcceptedType, Extends};
use std::sync::LazyLock;

static NO_MARKS: LazyLock<MarksBook> = LazyLock::new(MarksBook::default);

fn held(
    namespace: &str,
    name: &str,
) -> SearchEntry {
    SearchEntry {
        installed: true,
        ..entry(namespace, name)
    }
}

fn net(
    namespace: &str,
    name: &str,
) -> SearchEntry {
    SearchEntry {
        provenance: None,
        ..entry(namespace, name)
    }
}

fn summary(ok: &[bool]) -> DiscoverySummary {
    DiscoverySummary {
        job_id: "j".into(),
        query: "q".into(),
        found: 0,
        verified: 0,
        skipped: 0,
        providers: ok
            .iter()
            .map(|ok| DiscoveryProvider {
                host: "h".into(),
                ok: *ok,
                returned: 0,
                reason: None,
                retry_after: None,
            })
            .collect(),
    }
}

fn input<'a>(
    local: &'a [SearchEntry],
    streamed: &'a [SearchEntry],
    selection: &'a Selection,
) -> ResultsInput<'a> {
    ResultsInput {
        app_page: None,
        marks: &NO_MARKS,
        query: "rust",
        phase: SearchPhase::Settled,
        local,
        streamed,
        summary: None,
        local_error: false,
        pass_failed: false,
        show_self_components: true,
        selection,
        sort: SortKey::Relevance,
    }
}

#[test]
fn held_arrows_go_to_the_vault_shelf_whichever_lane_they_came_from() {
    let local = [held("github.com/a/rust-one", "rust one")];
    let streamed = [
        held("github.com/b/rust-two", "rust two"),
        net("github.com/c/rust-three", "rust three"),
    ];
    let none = Selection::default();
    let model = build_results(&input(&local, &streamed, &none));
    assert_eq!(model.vault.len(), 2);
    assert_eq!(model.network.len(), 1);
    assert_eq!(model.count, 3);
}

#[test]
fn the_local_lane_is_narrowed_to_the_query_but_the_network_stays_whole() {
    let local = [
        held("github.com/a/rust-one", "rust one"),
        held("github.com/a/unrelated", "unrelated"),
    ];
    let streamed = [net("github.com/c/other", "other")];
    let none = Selection::default();
    let model = build_results(&input(&local, &streamed, &none));
    assert_eq!(model.count, 2);
    assert_eq!(model.vault[0].name, "rust one");
    assert_eq!(model.network[0].name, "other");
}

#[test]
fn an_arrow_is_never_on_screen_twice() {
    let a = held("github.com/a/rust-one", "rust one");
    let local = [a.clone()];
    let streamed = [a];
    let none = Selection::default();
    assert_eq!(build_results(&input(&local, &streamed, &none)).count, 1);
}

#[test]
fn a_streamed_copy_shows_when_the_local_one_was_narrowed_away() {
    let local = [held("github.com/a/unrelated", "unrelated")];
    let streamed = [held("github.com/a/unrelated", "unrelated")];
    let none = Selection::default();
    assert_eq!(build_results(&input(&local, &streamed, &none)).count, 1);
}

#[test]
fn quivers_own_components_hide_when_asked() {
    let streamed = [
        net("github.com/rabbytesoftware/quiver.core", "rust core"),
        net("github.com/x/rust", "rust"),
    ];
    let none = Selection::default();
    let mut i = input(&[], &streamed, &none);
    assert_eq!(build_results(&i).count, 2);
    i.show_self_components = false;
    assert_eq!(build_results(&i).count, 1);
}

#[test]
fn narrowing_to_nothing_is_said_not_silently_ignored_and_total_ignores_the_selection() {
    let streamed = [net("github.com/x/rust", "rust")];
    let selection = Selection {
        host: vec!["codeberg.org".into()],
        ..Selection::default()
    };
    let model = build_results(&input(&[], &streamed, &selection));
    assert!(model.narrowed_to_nothing);
    assert_eq!((model.count, model.total), (0, 1));
    assert!(model.empty.is_none());
}

#[test]
fn the_header_hides_for_a_blank_query_and_the_idle_line_shows() {
    let none = Selection::default();
    let mut i = input(&[], &[], &none);
    i.query = "";
    let model = build_results(&i);
    assert!(!model.show_header);
    assert_eq!(model.empty, Some(EmptyState::Idle));
}

#[test]
fn empty_states_follow_the_phase_and_the_refusals() {
    let none = Selection::default();
    let mut i = input(&[], &[], &none);
    i.local_error = true;
    assert_eq!(build_results(&i).empty, Some(EmptyState::Unreachable));
    i.local_error = false;
    for early in [
        SearchPhase::Idle,
        SearchPhase::Local,
        SearchPhase::Discovering,
    ] {
        i.phase = early;
        assert_eq!(build_results(&i).empty, None, "{early:?}");
    }
    i.phase = SearchPhase::Settled;
    assert_eq!(build_results(&i).empty, Some(EmptyState::EmptyEverywhere));
    let refused = summary(&[true, false]);
    i.summary = Some(&refused);
    assert_eq!(build_results(&i).empty, Some(EmptyState::WithRefusal));
    i.pass_failed = true;
    assert_eq!(build_results(&i).empty, None);
}

#[test]
fn sorting_waits_for_the_answer_to_stop_moving() {
    let none = Selection::default();
    let mut i = input(&[], &[], &none);
    for (phase, sortable) in [
        (SearchPhase::Settled, true),
        (SearchPhase::Local, true),
        (SearchPhase::Discovering, false),
        (SearchPhase::Settling, false),
    ] {
        i.phase = phase;
        assert_eq!(build_results(&i).sortable, sortable, "{phase:?}");
    }
    i.phase = SearchPhase::Discovering;
    let model = build_results(&i);
    assert!(model.discovering && model.searching);
}

#[test]
fn the_source_line_says_it_in_plain_words() {
    let tr = Translator::default();
    assert_eq!(
        SourceLine {
            sources: 2,
            unavailable: 1
        }
        .text(&tr),
        "Searched 2 sources · 1 unavailable"
    );
    assert_eq!(
        SourceLine {
            sources: 1,
            unavailable: 0
        }
        .text(&tr),
        "Searched 1 source"
    );
    let s = summary(&[true, true, false]);
    let none = Selection::default();
    let mut i = input(&[], &[], &none);
    i.summary = Some(&s);
    assert_eq!(
        build_results(&i).source_line,
        Some(SourceLine {
            sources: 3,
            unavailable: 1
        })
    );
}

fn extension(
    namespace: &str,
    state: ArrowState,
) -> LibraryArrow {
    LibraryArrow {
        entry: crate::domain::ArrowEntry {
            state,
            ..kept(&format!("{namespace}@stable"), namespace)
        },
        extends: Some(Extends {
            namespace: "github.com/x/app".into(),
            extension_type: "tool".into(),
        }),
        accepts: vec![],
        parent: Some("github.com/x/app@stable".into()),
    }
}

fn shelves(model: &ResultsModel) -> (Vec<&str>, Vec<&str>) {
    (
        model.vault.iter().map(|e| e.namespace.as_str()).collect(),
        model.network.iter().map(|e| e.namespace.as_str()).collect(),
    )
}

#[test]
fn an_apps_page_shows_what_is_installed_until_something_is_typed() {
    let library = [
        extension("github.com/a/rust-tool", ArrowState::Ready),
        extension("github.com/a/lint", ArrowState::Running),
        extension("github.com/a/rust-later", ArrowState::Absent),
        kept("github.com/x/app@stable", "App").into(),
    ];
    let accepts = [AcceptedType {
        key: "tool".into(),
        label: "Tool".into(),
        plural: "Tools".into(),
    }];
    let page = AppPage {
        namespace: "github.com/x/app@stable",
        accepts: &accepts,
        library: &library,
    };
    let local = [
        held("github.com/a/rust-tool", "rust tool"),
        held("github.com/a/rust-later", "rust later"),
    ];
    let streamed = [net("github.com/b/rust-new", "rust new")];
    let none = Selection::default();
    let nothing_typed = ResultsInput {
        query: "",
        phase: SearchPhase::Idle,
        app_page: Some(&page),
        ..input(&[], &[], &none)
    };
    let typed = ResultsInput {
        app_page: Some(&page),
        ..input(&local, &streamed, &none)
    };
    for (asked, label, types, vault, network) in [
        (
            nothing_typed,
            text::EXTENSIONS_COUNT,
            2,
            vec!["github.com/a/rust-tool", "github.com/a/lint"],
            vec![],
        ),
        (
            typed,
            text::RESULTS_COUNT,
            2,
            vec!["github.com/a/rust-tool"],
            vec!["github.com/a/rust-later", "github.com/b/rust-new"],
        ),
    ] {
        let model = build_results(&asked);
        assert_eq!(shelves(&model), (vault, network));
        assert_eq!(
            (
                model.count_label,
                model.vault_title,
                model.facets.types[0].count
            ),
            (label, text::SHELF_INSTALLED, types)
        );
        assert!(model.show_header && model.sortable && model.empty.is_none());
    }
}
