use serde_json::json;

use super::*;
use crate::arrow_details::banner::example_game::{game, step, PLATFORM};
use crate::domain::{
    ArrowDetail, ArrowState, ArrowStepDefinition, ExposedEntry, Exposes, MethodKind,
};
use crate::i18n::Translator;

fn entry(name: &str) -> ExposedEntry {
    ExposedEntry {
        name: name.into(),
        path: "bin/game".into(),
    }
}

fn exposing_game() -> ArrowDetail {
    let mut detail = game(ArrowState::Ready);
    detail.targets[0].exposes = Exposes {
        cli: vec![entry("game")],
        desktop: vec![entry("Game")],
    };
    detail.targets[0].lifecycle.uninstall = vec![step("Clean", "rm")];
    detail
}

fn titles(
    detail: &ArrowDetail,
    method: &str,
) -> Vec<String> {
    let tr = Translator::default();
    steps_of(detail, PLATFORM, method)
        .iter()
        .map(|step| step.line(&tr).title)
        .collect()
}

#[test]
fn what_core_adds_to_the_machine_is_told_with_the_steps_that_do_it() {
    let detail = exposing_game();
    let added = [
        "Adds the app Game",
        "Adds the command game to your terminal",
    ];
    for (method, expected) in [
        ("install", vec!["Unpack", "Accept", added[0], added[1]]),
        ("update", vec!["Unpack", added[0], added[1]]),
        ("execute", vec!["Serve"]),
        (
            "uninstall",
            vec!["Removes the apps and commands it added", "Clean"],
        ),
        ("unknown", vec![]),
    ] {
        assert_eq!(titles(&detail, method), expected, "{method}");
    }
}

#[test]
fn a_step_uses_the_variables_its_texts_name() {
    let steps = steps_of(&game(ArrowState::Ready), PLATFORM, "install");
    let uses = |name| steps.iter().map(|step| step.uses(name)).collect::<Vec<_>>();
    assert_eq!(uses("TOKEN"), [false, true]);
    assert_eq!(uses("TOK"), [false, false]);
}

#[test]
fn methods_come_in_cores_order_or_from_the_manifest_on_an_older_host() {
    let named = |detail: &ArrowDetail| {
        method_names(detail, PLATFORM)
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>()
    };
    let mut detail = exposing_game();
    assert_eq!(
        named(&detail),
        [
            "install",
            "update",
            "execute",
            "stop",
            "uninstall",
            "wipe",
            "backup",
            "restore",
            "announce",
            "map"
        ]
    );
    detail.methods = None;
    detail.targets[0].methods = vec![serde_json::from_value(serde_json::json!({
        "name": "wipe", "description": "", "available_in": [], "steps": []
    }))
    .unwrap()];
    assert_eq!(
        named(&detail),
        ["install", "update", "execute", "uninstall", "wipe"]
    );
    assert_eq!(
        method_names(&detail, PLATFORM).last(),
        Some(&("wipe".to_string(), MethodKind::Custom))
    );
}

#[test]
fn a_step_without_a_title_has_no_empty_line_before_a_start() {
    let signal =
        |title: &str| json!({"type": "signal", "title": title, "signal": "kill", "timeout": ""});
    let sends = "Sends a signal to the running process.";
    let unpacks = "Unpacks the downloaded archive.";
    let extract = |title: &str| json!({"type": "extract", "title": title});
    for (sent, title, line) in [
        (signal("End it"), "End it", Some(sends)),
        (signal(" \t"), "Asks it to stop (kill)", Some(sends)),
        (extract("Unpack"), "Unpack", Some(unpacks)),
        (extract(""), unpacks, None),
    ] {
        let step = MethodStep::declared(&serde_json::from_value(sent.clone()).unwrap(), PLATFORM);
        let expected = StepLine {
            title: title.into(),
            line: line.map(Into::into),
        };
        assert_eq!(step.line(&Translator::default()), expected, "{sent}");
    }
}

#[test]
fn a_kind_of_step_is_known_by_the_name_core_gives_it() {
    for name in [
        "extract",
        "portable",
        "dependencies",
        "expose",
        "unexpose",
        "mount",
    ] {
        let sent = json!({"type": name, "title": ""});
        let step: ArrowStepDefinition = serde_json::from_value(sent).unwrap();
        assert_eq!(StepKind::named(name), StepKind::of(&step), "{name}");
    }
}
