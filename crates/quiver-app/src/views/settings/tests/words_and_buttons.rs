use std::collections::BTreeSet;

use gpui::TestAppContext;
use quiver_state::domain::{ArrowDetail, LastReturn, Outcome, StepProgress, StepStatus};
use quiver_state::downloads::HostDownloads;
use quiver_state::settings::{PathStatus, QuiverPart, Release, SettingsTab};

use super::walk::Walk;

const WIDTHS: [f32; 4] = [1440.0, 1200.0, 1000.0, 800.0];
const LINE: f32 = 17.4;
const FOLDER: &str = "/home/somebody/a-folder/with-a-long-name/and-another-one/.quiver/bin";
const PROBLEM: &str = "a file is not the one the manifest names, so nothing was installed and the \
     release that was there before is still in its place";

fn failed_detail() -> ArrowDetail {
    let step = StepProgress {
        index: 0,
        title: String::new(),
        status: StepStatus::Failed,
        step_type: "run".into(),
        error: Some(PROBLEM.into()),
        note: None,
        download: None,
    };
    ArrowDetail {
        last_return: Some(LastReturn {
            method: "_update".into(),
            outcome: Outcome::Failed,
            steps: vec![step],
            ..LastReturn::default()
        }),
        ..ArrowDetail::default()
    }
}

fn words_end_before(
    walk: &mut Walk<'_>,
    words: &'static str,
    buttons: &[&'static str],
) {
    for width in WIDTHS {
        walk.is_as_wide_as(width);
        let text = walk.bounds(words);
        for button in buttons {
            let control = walk.bounds(button);
            let is_beside = text.right() < control.left();
            let is_above = text.bottom() <= control.top();
            assert!(
                is_beside || is_above,
                "{button} at {width}: {text:?} {control:?}"
            );
        }
    }
    walk.is_as_wide_as(1200.0);
    let height = f32::from(walk.bounds(words).size.height);
    assert!(height > LINE + 1.0, "{words} breaks: {height}");
}

#[gpui::test]
async fn the_words_about_the_path_end_before_its_button(cx: &mut TestAppContext) {
    let mut walk = Walk::on(SettingsTab::Engine, cx).await;
    walk.with_core(|core, cx| {
        core.path.loaded(Ok(PathStatus {
            bin_dir: FOLDER.into(),
            on_path: false,
            configured: false,
            files: vec!["/home/somebody/.zshrc".into()],
        }));
        cx.notify();
    });
    let button = "settings.engine.path.setup";
    words_end_before(&mut walk, "settings.engine.path.description", &[button]);
}

#[gpui::test]
async fn the_reason_of_a_failed_update_ends_before_the_buttons(cx: &mut TestAppContext) {
    for (tab, words, buttons) in [
        (
            SettingsTab::Engine,
            "settings.core.actions.description",
            &["settings.core.check", "settings.core.update"][..],
        ),
        (
            SettingsTab::General,
            "settings.about.core.description",
            &["settings.about.core.update"],
        ),
    ] {
        let mut walk = Walk::on(tab, cx).await;
        walk.with_core(|core, cx| {
            let card = core.updates.card_mut(QuiverPart::Core);
            let number = card.reads.begin();
            card.read(number, Some(failed_detail()));
            card.hear(&BTreeSet::new(), &HostDownloads::default());
            card.available = Some(Release::named("v99"));
            cx.notify();
        });
        words_end_before(&mut walk, words, buttons);
    }
}
