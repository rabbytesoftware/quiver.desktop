use quiver_state::domain::ArrowState;
use quiver_state::dto::arrow::{ArrowListResponseItemDto, InstalledVersionDto};
use quiver_state::dto::search::MediaDto;

use super::example::{assert_reads, strings, Check};
use super::extensions::{crowbar_types, extends_crowbar};

pub const CHECKS: &[Check] = &[("arrow_list.json", |example| {
    assert_reads(example, vec![crowbar(), jira(), blender()]);
})];

fn media(icon: &str) -> MediaDto {
    MediaDto {
        icon: Some(icon.into()),
        banner: Some(String::new()),
    }
}

fn crowbar() -> ArrowListResponseItemDto {
    ArrowListResponseItemDto {
        namespace: "github.com/char2cs/crowbar".into(),
        name: "Crowbar".into(),
        description: "Many coding agents, one window".into(),
        tags: strings(["developer-tools"]),
        media: Some(media("https://example.com/crowbar.png")),
        versions: vec![InstalledVersionDto {
            reference: "stable".into(),
            resolved_ref: Some("v1.4.0".into()),
            state: ArrowState::Running,
            installed_at: Some("2026-12-20T10:00:00Z".into()),
            last_used_at: Some("2026-12-23T08:00:00Z".into()),
            startable: Some(true),
        }],
        origin: Some("declared".into()),
        confidence: None,
        extends: None,
        accepts: Some(crowbar_types()),
        parent: None,
        compatible_os: strings(["darwin/arm64", "linux/amd64"]),
        stars: Some(1240),
        startable: Some(true),
        host_confidence: None,
    }
}

fn jira() -> ArrowListResponseItemDto {
    ArrowListResponseItemDto {
        namespace: "github.com/acme/crowbar-jira".into(),
        name: "Jira".into(),
        description: "Jira issues beside every chat".into(),
        tags: strings(["quiver-ext-crowbar"]),
        media: Some(media("")),
        versions: vec![InstalledVersionDto {
            reference: "stable".into(),
            resolved_ref: Some("v0.3.0".into()),
            state: ArrowState::Ready,
            installed_at: Some("2026-12-21T09:30:00Z".into()),
            last_used_at: None,
            startable: Some(false),
        }],
        origin: Some("declared".into()),
        confidence: None,
        extends: Some(extends_crowbar()),
        accepts: None,
        parent: Some("github.com/char2cs/crowbar@stable".into()),
        compatible_os: strings(["darwin/arm64", "linux/amd64"]),
        stars: None,
        startable: Some(false),
        host_confidence: None,
    }
}

fn blender() -> ArrowListResponseItemDto {
    ArrowListResponseItemDto {
        namespace: "github.com/acme/blender".into(),
        name: "Blender".into(),
        description: "3D creation suite".into(),
        tags: strings(["graphics"]),
        media: Some(media("")),
        versions: vec![InstalledVersionDto {
            reference: "stable".into(),
            resolved_ref: Some(String::new()),
            state: ArrowState::Absent,
            installed_at: None,
            last_used_at: None,
            startable: Some(true),
        }],
        origin: Some("inferred".into()),
        confidence: Some("medium".into()),
        extends: None,
        accepts: None,
        parent: None,
        compatible_os: strings(["darwin/arm64", "windows/arm64"]),
        stars: Some(0),
        startable: Some(true),
        host_confidence: Some("high".into()),
    }
}
