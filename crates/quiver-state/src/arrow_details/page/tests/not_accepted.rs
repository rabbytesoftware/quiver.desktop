use super::*;
use crate::domain::DownloadFailure;

const CODE: &str = "extension_not_accepted";
const THEME: &str = "github.com/acme/plain-theme@stable";

#[test]
fn a_job_that_an_extension_stops_names_it_on_the_page() {
    let library = [ArrowEntry {
        namespace: THEME.into(),
        name: "Plain Theme".into(),
        ..ArrowEntry::default()
    }];
    let mut downloads = job(DownloadVerb::Update, DownloadStage::Failed, None);
    downloads.queue.jobs[0].failure = Some(DownloadFailure {
        code: CODE.into(),
        message: "the arrow this extends does not accept it".into(),
        detail: Some(json!({"namespaces": [THEME], "problems": [{"rule": "ports_not_allowed"}]})),
    });
    let detail = game(S::Outdated);
    let page = page_of(&PageInput {
        entries: &library,
        ..input(&detail, &downloads)
    });
    assert_eq!(
        page.notice.unwrap().line,
        "Couldn't update Game: the arrow this extends does not accept it"
    );
}
