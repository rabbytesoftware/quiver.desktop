use super::*;
use crate::arrow_details::not_accepted::Refusal;
use crate::core_api::ApiError;
use crate::domain::DownloadFailure;
use crate::Error;

const CODE: &str = "extension_not_accepted";
const SENTENCE: &str = "the arrow this extends does not accept it";
const THEME: &str = "github.com/acme/plain-theme@stable";
const PARENT: &str = "github.com/acme/parent@stable";

fn library() -> Vec<ArrowEntry> {
    [(THEME, "Plain Theme"), (PARENT, "E2E Parent")]
        .map(|(namespace, name)| ArrowEntry {
            namespace: namespace.into(),
            name: name.into(),
            ..ArrowEntry::default()
        })
        .into()
}

fn detail() -> serde_json::Value {
    json!({"namespaces": [THEME], "problems": ["themes: no folder"]})
}

fn refused() -> TryFailure {
    let answer = Err(Error::Api(ApiError {
        code: Some(CODE.into()),
        detail: Some(Box::new(detail())),
        ..ApiError::new(SENTENCE, 422)
    }));
    TryFailure::of_start(&answer).unwrap()
}

fn line_of(
    detail: &ArrowDetail,
    entries: &[ArrowEntry],
    tried: Action,
    downloads: &HostDownloads,
) -> String {
    let failed = FailedTry {
        shown_on: detail.namespace.clone(),
        acts_on: detail.namespace.clone(),
        tried: Tried::Action(tried),
        failure: refused(),
    };
    let failed_try = downloads.queue.jobs.is_empty().then_some(&failed);
    let page = page_of(&PageInput {
        failed_try,
        entries,
        ..input(detail, downloads)
    });
    page.notice.unwrap().line
}

#[test]
fn a_refusal_names_the_extensions_of_a_parent_and_the_parent_of_an_extension() {
    let theme = ArrowDetail {
        namespace: THEME.into(),
        name: "Plain Theme".into(),
        parent: Some(PARENT.into()),
        ..game(S::Ready)
    };
    let not_installed = ArrowDetail {
        parent: None,
        extends: Some(Extends {
            namespace: "github.com/acme/parent".into(),
            extension_type: "themes".into(),
        }),
        ..theme.clone()
    };
    let backup = Action::Run("backup".into());
    for (arrow, tried, line) in [
        (
            game(S::Outdated),
            Action::Update,
            "Couldn't update Game: Plain Theme would no longer fit",
        ),
        (
            theme.clone(),
            Action::Start,
            "Couldn't start Plain Theme: E2E Parent doesn't accept it: themes: no folder",
        ),
        (
            theme,
            backup,
            "Couldn't run backup on Plain Theme: E2E Parent doesn't accept it: themes: no folder",
        ),
        (
            not_installed,
            Action::Install,
            "Couldn't install Plain Theme: E2E Parent doesn't accept it: themes: no folder",
        ),
    ] {
        let said = line_of(&arrow, &library(), tried, &HostDownloads::default());
        assert_eq!(said, line);
    }
}

#[test]
fn a_job_that_fails_for_it_says_the_same_on_the_page() {
    let mut downloads = job(DownloadVerb::Update, DownloadStage::Failed, None);
    downloads.queue.jobs[0].failure = Some(DownloadFailure {
        code: CODE.into(),
        message: SENTENCE.into(),
        detail: Some(detail()),
    });
    let said = line_of(&game(S::Outdated), &library(), Action::Update, &downloads);
    assert_eq!(
        said,
        "Couldn't update Game: Plain Theme would no longer fit"
    );
}

#[test]
fn a_refusal_that_names_nothing_says_what_core_says() {
    let detail = game(S::Outdated);
    let failure = TryFailure::NotAccepted {
        refusal: Refusal {
            extensions: Vec::new(),
            problems: Vec::new(),
        },
        message: SENTENCE.into(),
    };
    let failed = FailedTry {
        shown_on: GAME.into(),
        acts_on: GAME.into(),
        tried: Tried::Action(Action::Update),
        failure,
    };
    let page = page_of(&PageInput {
        failed_try: Some(&failed),
        ..input(&detail, &HostDownloads::default())
    });
    let line = format!("Couldn't update Game: {SENTENCE}");
    assert_eq!(page.notice.unwrap().line, line);
}
