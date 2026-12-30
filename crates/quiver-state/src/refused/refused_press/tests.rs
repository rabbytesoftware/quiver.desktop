use serde_json::json;

use super::*;
use crate::arrow_details::not_accepted::Refusal;
use crate::arrow_details::release_variables::{ReleaseFailure, ReleaseResolveErrorKind};
use crate::core_api::ApiError;
use crate::domain::{ArrowEntry, ArrowState};

const GAME: &str = "github.com/acme/game@stable";
const THEME: &str = "github.com/acme/plain-theme@stable";
const PARENT: &str = "github.com/acme/parent@stable";
const HOST: &str = "local";
const LINUX: &str = "linux/amd64";
const MESSAGE: &str = "the arrow this extends does not accept it";

fn library() -> Vec<ArrowEntry> {
    [(THEME, "Plain Theme"), (PARENT, "E2E Parent")]
        .map(|(namespace, name)| ArrowEntry {
            namespace: namespace.into(),
            name: name.into(),
            ..ArrowEntry::default()
        })
        .into()
}

fn press_of(
    action: Action,
    failure: &TryFailure,
    other_host: Option<&str>,
) -> RefusedPress {
    let request = StartRequest::new(HOST, GAME, action);
    let arrow = TriedArrow {
        namespace: GAME,
        name: "Game",
        other_host,
        entries: &library(),
    };
    RefusedPress::of_start(&request, failure, &arrow, &Translator::default())
}

fn press(
    title: &str,
    reason: &str,
    way_on: Option<WayOn>,
) -> RefusedPress {
    RefusedPress {
        title: title.into(),
        reason: Some(reason.into()),
        way_on,
    }
}

#[test]
fn a_refused_start_says_what_failed_and_why_and_what_can_be_done() {
    let anyway = StartRequest::new(HOST, GAME, Action::AddToLibrary).on_any_platform();
    let configure = WayOn::Configure {
        host: HOST.into(),
        arrow: GAME.into(),
    };
    let refused = Error::Api(ApiError::new("a service cannot start", 422));
    for (action, failure, wanted) in [
        (
            Action::Start,
            TryFailure::Failed(refused),
            press("Couldn't start Game", "A service cannot start.", None),
        ),
        (
            Action::Install,
            TryFailure::Failed(Error::Api(ApiError {
                code: Some("missing_variable".into()),
                ..ApiError::new("required variable not provided: \"PORT\"", 422)
            })),
            press(
                "Couldn't install Game",
                "Required variable not provided: \"PORT\".",
                Some(configure.clone()),
            ),
        ),
        (
            Action::Install,
            TryFailure::Failed(Error::NeedNotInstalled {
                namespace: PARENT.into(),
                reason: Some("no room left".into()),
            }),
            press(
                "Couldn't install Game",
                "E2E Parent couldn't be installed: no room left.",
                None,
            ),
        ),
        (
            Action::Install,
            TryFailure::Failed(Error::NeedNotInstalled {
                namespace: GAME.into(),
                reason: None,
            }),
            press("Couldn't install Game", "game couldn't be installed.", None),
        ),
        (
            Action::Start,
            TryFailure::Failed(Error::HostChanged),
            press("Couldn't start Game", "Another host is in use.", None),
        ),
        (
            Action::Start,
            TryFailure::ParentMissing(PARENT.into()),
            press("Couldn't start Game", "E2E Parent isn't installed.", None),
        ),
        (
            Action::Install,
            TryFailure::OtherPlatform(LINUX.into()),
            press(
                "Couldn't install Game",
                "Not made for Linux · x86_64.",
                None,
            ),
        ),
        (
            Action::AddToLibrary,
            TryFailure::OtherPlatform(LINUX.into()),
            press(
                "Couldn't add Game to your library",
                "Not made for Linux · x86_64.",
                Some(WayOn::Anyway(anyway)),
            ),
        ),
        (
            Action::Run("backup".into()),
            TryFailure::FixValues(vec![
                ("GAME_PORT".into(), FieldError::BelowMin(1.0)),
                ("SLOTS".into(), FieldError::NotANumber),
            ]),
            press(
                "Couldn't run backup on Game",
                "GAME_PORT: At least 1, SLOTS: Enter a number.",
                Some(configure),
            ),
        ),
    ] {
        assert_eq!(press_of(action, &failure, None), wanted, "{failure:?}");
    }
}

#[test]
fn a_release_without_a_file_for_another_host_names_that_host() {
    let failure = TryFailure::ReleaseFailed(ReleaseFailure {
        kind: ReleaseResolveErrorKind::NoAsset,
        detail: String::new(),
    });
    for (other_host, named) in [(None, "this computer"), (Some("Lab"), "Lab")] {
        let reason = format!("This Quiver release doesn't include a download for {named}.");
        let wanted = press("Couldn't update Game", &reason, None);
        assert_eq!(press_of(Action::Update, &failure, other_host), wanted);
    }
}

#[test]
fn a_refusal_names_the_parent_of_an_extension() {
    let detail = json!({"namespaces": [THEME], "problems": [{"rule": "ports_not_allowed"}]});
    let known = Refusal::of("extension_not_accepted", Some(&detail)).unwrap();
    let unknown = Refusal {
        problems: Vec::new(),
    };
    for (refusal, parent, reason) in [
        (
            known.clone(),
            None,
            "The arrow this extends does not accept it.",
        ),
        (
            known,
            Some(PARENT),
            "E2E Parent doesn't accept it: it has ports.",
        ),
        (unknown, None, "The arrow this extends does not accept it."),
    ] {
        let failure = TryFailure::NotAccepted {
            refusal,
            parent: parent.map(Into::into),
            message: MESSAGE.into(),
        };
        let wanted = press("Couldn't update Game", reason, None);
        assert_eq!(press_of(Action::Update, &failure, None), wanted);
    }
}

#[test]
fn an_uninstall_names_the_extensions_that_stay() {
    let failure = TryFailure::ExtensionStays {
        extensions: vec!["Linear".into(), "Jira".into()],
        message: "exit status 1".into(),
    };
    let arrow = TriedArrow {
        namespace: GAME,
        name: "Game",
        other_host: None,
        entries: &[],
    };
    let tr = Translator::default();
    let told = RefusedPress::of_try(&Tried::Uninstall, &failure, &arrow, &tr);
    let reason = "Linear, Jira couldn't be removed: exit status 1.";
    assert_eq!(told, press("Couldn't uninstall Game", reason, None));
}

#[test]
fn one_line_holds_the_title_and_the_reason() {
    let bare = RefusedPress::saying("Couldn't pin osu!".into(), String::new());
    assert_eq!(bare.in_one_line(), "Couldn't pin osu!");
    let whole = press("Couldn't install osu!", "No room left.", None);
    assert_eq!(whole.in_one_line(), "Couldn't install osu! No room left.");
}

fn missing_value(
    affected: Option<&str>,
    row: &str,
) -> TryFailure {
    TryFailure::Failed(Error::Api(ApiError {
        code: Some("missing_variable".into()),
        detail: affected.map(|namespace| Box::new(json!({"namespaces": [namespace]}))),
        namespace: Some(row.into()),
        ..ApiError::new("required variable not provided: \"PORT\"", 422)
    }))
}

#[test]
fn a_missing_value_is_filled_in_on_the_arrow_that_misses_it() {
    const NIGHTLY: &str = "github.com/acme/game@nightly";
    const MISSING: &str = "Required variable not provided: \"PORT\".";
    let nightly = Action::Switch {
        to: "nightly".into(),
    };
    let of_service = format!("Couldn't start E2E Parent: {MISSING}");
    for (action, failure, title, reason, arrow) in [
        (
            Action::Start,
            missing_value(Some(PARENT), GAME),
            "Couldn't start Game",
            of_service.as_str(),
            PARENT,
        ),
        (
            Action::Start,
            missing_value(None, GAME),
            "Couldn't start Game",
            MISSING,
            GAME,
        ),
        (
            nightly,
            missing_value(None, NIGHTLY),
            "Couldn't switch Game",
            MISSING,
            NIGHTLY,
        ),
    ] {
        let configure = WayOn::Configure {
            host: HOST.into(),
            arrow: arrow.into(),
        };
        let wanted = press(title, reason, Some(configure));
        assert_eq!(press_of(action, &failure, None), wanted);
    }
}

#[test]
fn only_a_start_names_another_arrow_as_what_did_not_start() {
    let needed = TryFailure::Failed(Error::Api(ApiError {
        detail: Some(Box::new(json!({"namespaces": [PARENT]}))),
        ..ApiError::new("other arrows depend on this arrow", 422)
    }));
    let reason = "Other arrows depend on this arrow.";
    let wanted = press("Couldn't update Game", reason, None);
    assert_eq!(press_of(Action::Update, &needed, None), wanted);
}

#[test]
fn an_update_core_still_finishes_is_named_as_the_reason() {
    use ArrowState::{Outdated, Ready, Running};
    const FINISHING: &str = "The last update isn't finished yet.";
    const SAID: &str = "State violation.";
    let switch = || Action::Switch {
        to: "nightly".into(),
    };
    let wrong_state = |affected: Option<&str>| {
        let detail = affected.map(|namespace| Box::new(json!({"namespaces": [namespace]})));
        TryFailure::Failed(Error::Api(ApiError {
            code: Some("state_violation".into()),
            detail,
            ..ApiError::new("state violation", 422)
        }))
    };
    for (action, state, affected, title, reason) in [
        (Action::Update, Ready, None, "update", FINISHING),
        (Action::Update, Outdated, None, "update", FINISHING),
        (switch(), Ready, None, "switch", FINISHING),
        (switch(), Ready, Some(THEME), "switch", SAID),
        (Action::Update, Running, None, "update", SAID),
        (Action::Start, Ready, None, "start", SAID),
    ] {
        let row = ArrowEntry {
            namespace: GAME.into(),
            state,
            ..ArrowEntry::default()
        };
        let arrow = TriedArrow {
            namespace: GAME,
            name: "Game",
            other_host: None,
            entries: &[row],
        };
        let request = StartRequest::new(HOST, GAME, action);
        let tr = Translator::default();
        let told = RefusedPress::of_start(&request, &wrong_state(affected), &arrow, &tr);
        let title = format!("Couldn't {title} Game");
        assert_eq!(told, press(&title, reason, None), "{state:?}");
    }
}
