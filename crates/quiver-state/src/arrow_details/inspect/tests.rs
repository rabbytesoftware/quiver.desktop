use serde_json::{json, Value};

use super::*;
use crate::arrow_details::banner::example_game::{game, step, PLATFORM};
use crate::arrow_details::banner::STOP;
use crate::domain::{ArrowDetail, ArrowOrigin, ArrowPort, ArrowState, ArrowTarget, PortProtocol};
use crate::i18n::Translator;

fn port(required: bool) -> ArrowPort {
    ArrowPort {
        name: "GAME_PORT".into(),
        protocol: PortProtocol::Udp,
        default: 25565,
        required,
    }
}

fn inspected(
    detail: &ArrowDetail,
    picked: Option<&str>,
) -> Inspected {
    Inspected::of(detail, PLATFORM, picked, &Translator::default())
}

fn command_row(
    title: &str,
    command: &str,
) -> StepRow {
    StepRow {
        icon: RowIcon::Command,
        title: title.into(),
        line: Some(command.into()),
        needs_admin: false,
    }
}

fn port_row(line: &str) -> StepRow {
    StepRow {
        icon: RowIcon::Port,
        title: "Uses port 25565 (UDP)".into(),
        line: Some(line.into()),
        needs_admin: false,
    }
}

#[test]
fn each_method_says_what_it_does_and_its_own_ones_when_they_are_there() {
    let mut detail = game(ArrowState::Ready);
    detail.netbridge = vec![port(true)];
    detail.targets[0].lifecycle.update = vec![];
    let groups = inspected(&detail, None).groups;
    assert_eq!(
        groups[0],
        MethodGroup {
            method: "install".into(),
            title: "When you install it".into(),
            is_custom: false,
            available: None,
            rows: vec![
                command_row("Unpack", "tar"),
                command_row("Accept", "accept ${TOKEN}"),
            ],
        }
    );
    assert_eq!(
        groups[1].rows,
        [
            command_row("Serve", "serve --port ${GAME_PORT}"),
            port_row("GAME_PORT, required"),
        ]
    );
    let shown: Vec<(&str, Option<&str>)> = groups
        .iter()
        .map(|group| (group.title.as_str(), group.available.as_deref()))
        .collect();
    assert_eq!(
        shown,
        [
            ("When you install it", None),
            ("When you start it", None),
            ("wipe", Some("Available when ready")),
            ("backup", Some("Available when running")),
            ("restore", Some("Available when ready")),
            ("announce", Some("Available when running")),
            ("map", Some("Available when ready or running")),
        ]
    );
}

#[test]
fn ports_have_their_own_place_when_nothing_starts() {
    let mut detail = game(ArrowState::Ready);
    detail.netbridge = vec![port(false)];
    detail.targets[0].lifecycle.execute = vec![];
    detail.methods = None;
    let groups = inspected(&detail, None).groups;
    let last = groups.last().unwrap();
    assert_eq!(last.title, "While it runs");
    assert_eq!(last.rows, [port_row("GAME_PORT, optional")]);
}

#[test]
fn a_platform_can_be_picked_and_the_hosts_own_says_so() {
    let mut detail = game(ArrowState::Ready);
    detail.targets.push(ArrowTarget {
        platform: "darwin/arm64".into(),
        ..ArrowTarget::default()
    });
    let own = inspected(&detail, None);
    let labels: Vec<&str> = own.choices.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, ["macOS · arm64", "Linux · x86_64 (this computer)"]);
    assert_eq!(own.platform, PLATFORM);
    assert_eq!(
        inspected(&detail, Some("darwin/arm64")).platform,
        "darwin/arm64"
    );
}

#[test]
fn the_foot_says_the_license_the_maker_and_the_commit() {
    let written = game(ArrowState::Ready);
    let made = ArrowDetail {
        license: "MIT".into(),
        origin: Some(ArrowOrigin::Inferred),
        installed_commit: "0123456789abcdef".into(),
        ..game(ArrowState::Ready)
    };
    for (detail, expected) in [
        (
            written,
            [
                "No license declared",
                "Written by its repository",
                "Not installed",
            ],
        ),
        (
            made,
            [
                "MIT license",
                "Made by Quiver from its releases",
                "Commit 0123456789ab",
            ],
        ),
    ] {
        assert_eq!(inspected(&detail, None).foot, expected);
    }
}

#[test]
fn a_command_that_needs_an_administrator_is_marked() {
    let mut detail = game(ArrowState::Ready);
    let elevated = serde_json::from_value(serde_json::json!({
        "type": "run", "title": "Install driver", "command": "drv",
        "elevated": true, "timeout": ""
    }))
    .unwrap();
    detail.targets[0].lifecycle.install = vec![step("Unpack", "tar"), elevated];
    let marks: Vec<bool> = inspected(&detail, None).groups[0]
        .rows
        .iter()
        .map(|row| row.needs_admin)
        .collect();
    assert_eq!(marks, [false, true]);
}

#[test]
fn a_step_without_a_title_says_what_it_does_in_its_place() {
    let read = |title: &str, sent: Value| {
        let mut sent = sent;
        sent["title"] = title.into();
        let mut detail = game(ArrowState::Ready);
        detail.targets[0].lifecycle.stop = vec![serde_json::from_value(sent).unwrap()];
        let groups = inspected(&detail, None).groups;
        let stop = groups.into_iter().find(|group| group.method == STOP);
        stop.unwrap().rows
    };
    let row = |icon, title: &str, line: Option<&str>| StepRow {
        icon,
        title: title.into(),
        line: line.map(Into::into),
        needs_admin: false,
    };
    let signal = || json!({"type": "signal", "signal": "graceful", "timeout": ""});
    let extract = || json!({"type": "extract"});
    let fetch = || json!({"type": "fetch", "url": "https://example.com/", "to": "", "checksum": "", "timeout": ""});
    let downloads = "Downloads a file.";
    let asks = "Asks it to stop (graceful)";
    let unpacks = "Unpacks the downloaded archive.";
    for (title, sent, expected) in [
        ("Stop", signal(), row(RowIcon::Stop, "Stop", Some(asks))),
        ("", signal(), row(RowIcon::Stop, asks, None)),
        ("  ", signal(), row(RowIcon::Stop, asks, None)),
        ("Unpack", extract(), row(RowIcon::Folder, "Unpack", None)),
        ("", extract(), row(RowIcon::Folder, unpacks, None)),
        ("Get it", fetch(), row(RowIcon::Download, "Get it", None)),
        ("", fetch(), row(RowIcon::Download, downloads, None)),
    ] {
        assert_eq!(read(title, sent.clone()), [expected], "{title:?} {sent}");
    }
}
