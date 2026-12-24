use quiver_state::domain::{ArrowState, AvailableVersion};
use quiver_state::dto::arrow::{ArrowDetailDto, InferenceDto, PlatformInferenceDto};
use quiver_state::dto::platform::PlatformDto;
use quiver_state::dto::usage::UsageDto;

use super::example::{assert_reads, strings, Check};
use super::extensions::{crowbar_types, extends_crowbar};
use super::methods::{game_methods, without_consent};

pub const CHECKS: &[Check] = &[
    ("arrow_detail.json", |example| {
        assert_reads(example, game());
    }),
    ("arrow_detail_parent.json", |example| {
        assert_reads(example, crowbar());
    }),
    ("arrow_detail_extension.json", |example| {
        assert_reads(example, jira());
    }),
    ("usage.json", |example| {
        assert_reads(example, usage());
    }),
    ("platform.json", |example| {
        let platform = "linux/amd64".into();
        assert_reads(example, PlatformDto { platform });
    }),
    ("inference.json", |example| {
        assert_reads(example, emulated_on_windows());
    }),
    ("inference_general_warnings.json", |example| {
        assert_reads(example, unpinned());
    }),
];

fn usage() -> UsageDto {
    UsageDto {
        bytes: 412_345_678,
        files: 1204,
        measured_at: "2026-12-23T14:05:00Z".into(),
    }
}

fn on_platform<const N: usize>(
    confidence: &str,
    warnings: [&str; N],
) -> PlatformInferenceDto {
    PlatformInferenceDto {
        confidence: confidence.into(),
        warnings: strings(warnings),
    }
}

fn emulated_on_windows() -> InferenceDto {
    let platforms = [
        ("darwin/arm64".into(), on_platform("high", [])),
        ("windows/arm64".into(), on_platform("medium", ["emulated"])),
    ];
    InferenceDto {
        generator: Some("fletcher/1".into()),
        confidence: Some("medium".into()),
        warnings: strings(["emulated"]),
        platforms: Some(platforms.into_iter().collect()),
        general_warnings: None,
    }
}

fn unpinned() -> InferenceDto {
    let platforms = [("darwin/arm64".into(), on_platform("medium", []))];
    InferenceDto {
        generator: Some("fletcher/1".into()),
        confidence: Some("medium".into()),
        warnings: strings(["unpinned_rolling_tag"]),
        platforms: Some(platforms.into_iter().collect()),
        general_warnings: strings(["unpinned_rolling_tag"]),
    }
}

fn game() -> ArrowDetailDto {
    ArrowDetailDto {
        namespace: "github.com/acme/game@stable".into(),
        name: "Game".into(),
        description: "A small multiplayer game".into(),
        license: Some("MIT".into()),
        state: ArrowState::Ready,
        tags: strings(["game"]),
        installed_at: Some("2026-12-20T10:00:00Z".into()),
        last_used_at: Some("2026-12-22T21:15:00Z".into()),
        user_installed: true,
        selector_kind: Some("channel".into()),
        resolved_ref: Some("v1.4.0".into()),
        installed_commit: Some("4f0c2a9".into()),
        available: Some(AvailableVersion {
            reference: "v1.5.0".into(),
            commit: "b81d37e".into(),
        }),
        outdated: Some(true),
        active_run: None,
        last_return: None,
        origin: Some("inferred".into()),
        inference: Some(emulated_on_windows()),
        extends: None,
        accepts: None,
        parent: None,
        stars: Some(1240),
        methods: Some(game_methods()),
        usage: Some(usage()),
    }
}

fn crowbar() -> ArrowDetailDto {
    ArrowDetailDto {
        namespace: "github.com/char2cs/crowbar@stable".into(),
        name: "Crowbar".into(),
        description: "Many coding agents, one window".into(),
        license: Some("MIT".into()),
        state: ArrowState::Absent,
        tags: strings(["developer-tools"]),
        installed_at: None,
        last_used_at: None,
        user_installed: false,
        selector_kind: Some("channel".into()),
        resolved_ref: Some(String::new()),
        installed_commit: Some(String::new()),
        available: None,
        outdated: Some(false),
        active_run: None,
        last_return: None,
        origin: Some("declared".into()),
        inference: None,
        extends: None,
        accepts: Some(crowbar_types()),
        parent: None,
        stars: None,
        methods: Some(vec![]),
        usage: None,
    }
}

fn jira() -> ArrowDetailDto {
    ArrowDetailDto {
        namespace: "github.com/acme/crowbar-jira@stable".into(),
        name: "Jira".into(),
        description: "Jira issues beside every chat".into(),
        license: Some("MIT".into()),
        state: ArrowState::Ready,
        tags: strings(["quiver-ext-crowbar"]),
        installed_at: Some("2026-12-21T09:30:00Z".into()),
        last_used_at: None,
        user_installed: true,
        selector_kind: Some("channel".into()),
        resolved_ref: Some("v0.3.0".into()),
        installed_commit: Some("91ce55d".into()),
        available: None,
        outdated: Some(false),
        active_run: None,
        last_return: None,
        origin: Some("declared".into()),
        inference: None,
        extends: Some(extends_crowbar()),
        accepts: None,
        parent: Some("github.com/char2cs/crowbar@stable".into()),
        stars: None,
        methods: Some(vec![
            without_consent("install"),
            without_consent("uninstall"),
        ]),
        usage: None,
    }
}
