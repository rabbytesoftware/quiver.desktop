use super::*;
use crate::arrow_details::banner::Action;
use crate::arrow_details::removal::Removal;
use crate::core_api::ApiError;
use crate::domain::{AcceptedType, ArrowDetail, ArrowEntry, ArrowState, Extends};
use crate::Error;
use ArrowState as S;

const APP: &str = "github.com/char2cs/crowbar";
const STABLE: &str = "github.com/char2cs/crowbar@stable";
const NIGHTLY: &str = "github.com/char2cs/crowbar@nightly";
const LINEAR: &str = "github.com/acme/crowbar-linear@stable";

fn app(
    namespace: &str,
    state: ArrowState,
    used: &str,
) -> ArrowEntry {
    ArrowEntry {
        namespace: namespace.into(),
        name: "Crowbar".into(),
        state,
        last_used_at: Some(used.into()),
        ..ArrowEntry::default()
    }
}

fn extension(
    name: &str,
    kind: &str,
    state: ArrowState,
    parent: Option<&str>,
) -> ArrowEntry {
    ArrowEntry {
        namespace: format!("github.com/acme/crowbar-{}@stable", name.to_lowercase()),
        name: name.into(),
        state,
        extends: Some(Extends {
            namespace: APP.into(),
            extension_type: kind.into(),
        }),
        parent: parent.map(Into::into),
        ..ArrowEntry::default()
    }
}

fn library() -> Vec<ArrowEntry> {
    vec![
        app(STABLE, S::Ready, "2026-12-20T10:00:00Z"),
        app(NIGHTLY, S::Ready, "2026-12-22T10:00:00Z"),
        extension("Linear", "extension", S::Outdated, Some(STABLE)),
        extension("Jira", "extension", S::Ready, Some(STABLE)),
        extension("Dusk", "theme", S::Running, Some(NIGHTLY)),
        extension("Dawn", "theme", S::Absent, None),
    ]
}

fn names(entries: &[ArrowEntry]) -> Vec<&str> {
    entries.iter().map(|entry| entry.name.as_str()).collect()
}

fn accepts() -> Vec<AcceptedType> {
    [("theme", "Themes"), ("extension", "Extensions")]
        .map(|(key, plural)| AcceptedType {
            key: key.into(),
            label: key.into(),
            plural: plural.into(),
        })
        .to_vec()
}

fn detail(state: ArrowState) -> ArrowDetail {
    ArrowDetail {
        namespace: NIGHTLY.into(),
        state,
        accepts: accepts(),
        ..ArrowDetail::default()
    }
}

#[test]
fn each_version_of_an_app_shows_its_own_extensions() {
    let library = library();
    assert_eq!(names(&extensions_of(&library, STABLE)), ["Jira", "Linear"]);
    assert_eq!(names(&extensions_of(&library, NIGHTLY)), ["Dawn", "Dusk"]);
    assert!(library[2..]
        .iter()
        .all(|entry| !is_listed_alone(&library, entry)));
}

#[test]
fn the_version_it_sits_under_is_installed_first_then_used_last_and_never_a_toss_up() {
    let used = |namespace: &str, state, at: &str| app(namespace, state, at);
    let shown = |entries: &[ArrowEntry]| version_shown(entries, APP).map(|e| e.namespace.clone());
    let newer_absent = used(NIGHTLY, S::Absent, "2026-12-23T10:00:00Z");
    let mut entries = [used(STABLE, S::Ready, "2026-12-20T10:00:00Z"), newer_absent];
    assert_eq!(shown(&entries).as_deref(), Some(STABLE));
    entries[1].state = S::Installing;
    assert_eq!(shown(&entries).as_deref(), Some(STABLE));
    entries[1].state = S::Ready;
    assert_eq!(shown(&entries).as_deref(), Some(NIGHTLY));
    for tie in [Some("2026-12-20T10:00:00Z".to_string()), None] {
        entries
            .iter_mut()
            .for_each(|entry| entry.last_used_at = tie.clone());
        assert_eq!(shown(&entries).as_deref(), Some(NIGHTLY));
        entries.reverse();
        assert_eq!(shown(&entries).as_deref(), Some(NIGHTLY));
    }
    assert_eq!(shown(&[]), None);
}

#[test]
fn an_extension_whose_app_is_not_in_the_library_is_an_ordinary_row() {
    let alone = [extension("Dawn", "theme", S::Absent, None)];
    assert!(is_listed_alone(&alone, &alone[0]));
}

#[test]
fn an_extension_is_never_the_app_of_another() {
    let extending = |app: &str, name: &str, parent: Option<&str>| ArrowEntry {
        extends: Some(Extends {
            namespace: app.into(),
            extension_type: "theme".into(),
        }),
        ..extension(name, "theme", S::Ready, parent)
    };
    for parent in [None, Some("github.com/acme/crowbar-one@stable")] {
        let entries = [
            extending("github.com/acme/crowbar-two", "One", None),
            extending("github.com/acme/crowbar-one", "Two", parent),
        ];
        for entry in &entries {
            assert!(is_listed_alone(&entries, entry), "{parent:?}");
        }
    }
}

#[test]
fn an_app_counts_as_installed_when_one_of_its_versions_is() {
    for (states, expected) in [
        ([S::Absent, S::Ready], true),
        ([S::Absent, S::Installing], false),
    ] {
        let [stable, nightly] = states;
        let entries = [app(STABLE, stable, ""), app(NIGHTLY, nightly, "")];
        assert_eq!(has_installed_version(&entries, APP), expected, "{states:?}");
    }
    assert!(!has_installed_version(&library(), "github.com/acme/other"));
}

#[test]
fn an_installed_app_groups_them_by_its_own_types_with_only_the_button_they_need() {
    let row = |entry: ArrowEntry, button| ExtensionRow { entry, button };
    let kinds = accepts();
    assert_eq!(
        extensions_section(&detail(S::Ready), &library()),
        ExtensionsSection::Installed(vec![
            ExtensionGroup {
                kind: kinds[0].clone(),
                rows: vec![
                    row(
                        extension("Dawn", "theme", S::Absent, None),
                        Some(Action::Install)
                    ),
                    row(extension("Dusk", "theme", S::Running, Some(NIGHTLY)), None),
                ],
            },
            ExtensionGroup {
                kind: kinds[1].clone(),
                rows: vec![],
            },
        ])
    );
    let outdated = extension("Linear", "extension", S::Outdated, Some(STABLE));
    assert_eq!(ExtensionRow::of(outdated).button, Some(Action::Update));
}

#[test]
fn an_app_that_is_not_installed_offers_the_search_and_what_the_library_keeps_for_it() {
    let kinds = accepts();
    let kept = [
        app(NIGHTLY, S::Absent, ""),
        extension("Dawn", "theme", S::Absent, None),
    ];
    assert_eq!(
        extensions_section(&detail(S::Absent), &kept),
        ExtensionsSection::Search(vec![
            ExtensionGroup {
                kind: kinds[0].clone(),
                rows: vec![ExtensionRow::of(kept[1].clone())],
            },
            ExtensionGroup {
                kind: kinds[1].clone(),
                rows: vec![],
            },
        ])
    );
    assert_eq!(
        extensions_section(&ArrowDetail::default(), &library()),
        ExtensionsSection::Nothing
    );
}

#[test]
fn an_extension_needs_its_app_installed_first() {
    let jira = ArrowDetail {
        extends: Some(Extends {
            namespace: APP.into(),
            extension_type: "extension".into(),
        }),
        ..ArrowDetail::default()
    };
    assert_eq!(missing_parent(&library(), &jira), None);
    let absent = [app(STABLE, S::Absent, "")];
    for entries in [&absent[..], &[]] {
        assert_eq!(missing_parent(entries, &jira).as_deref(), Some(APP));
    }
    assert_eq!(missing_parent(&[], &ArrowDetail::default()), None);
}

#[test]
fn uninstalling_an_app_names_the_extensions_that_go_with_it() {
    assert_eq!(
        removal_question(&library(), STABLE, Removal::Uninstall),
        RemovalQuestion {
            removal: Removal::Uninstall,
            arrow: "Crowbar".into(),
            extensions: vec!["Jira".into(), "Linear".into()],
        }
    );
    let alone = removal_question(&library(), LINEAR, Removal::Uninstall);
    assert_eq!(alone.extensions, [""; 0]);
}

#[test]
fn leaving_the_library_names_every_extension_kept_there() {
    let entries = [
        app(STABLE, S::Absent, ""),
        ArrowEntry {
            parent: Some(STABLE.into()),
            ..app(LINEAR, S::Absent, "")
        },
    ];
    let count = |removal| removal_question(&entries, STABLE, removal).extensions.len();
    assert_eq!(count(Removal::Uninstall), 0);
    assert_eq!(count(Removal::RemoveFromLibrary), 1);
}

#[test]
fn an_extension_that_refuses_to_go_is_named_with_what_core_said() {
    let example: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/contract/error_extension_removal_failed.json"
    ))
    .unwrap();
    let refused = ApiError {
        code: Some("extension_removal_failed".into()),
        detail: Some(Box::new(example["detail"].clone())),
        ..ApiError::new("an extension could not be removed", 422)
    };
    assert_eq!(
        removal_answer(&library(), Err(refused.into())),
        RemovalAnswer::ExtensionStays {
            extensions: vec!["Linear".into()],
            message: "exit status 1".into(),
        }
    );
}

#[test]
fn giving_up_waiting_is_not_a_failure() {
    let answer = |answer| removal_answer(&library(), answer);
    assert_eq!(answer(Ok(())), RemovalAnswer::Started);
    assert_eq!(
        answer(Err(ApiError::new("timed out", 504).into())),
        RemovalAnswer::StillGoing
    );
    assert_eq!(
        answer(Err(Error::Backend("gone".into()))),
        RemovalAnswer::Refused("backend: gone".into())
    );
}
