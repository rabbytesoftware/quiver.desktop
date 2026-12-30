use quiver_state::dto::collection::{CollectionArrowDto, CollectionDetailDto, CollectionMediaDto};
use quiver_state::dto::home::{HomeDto, HomeShelfDto};
use quiver_state::dto::search::{MediaDto, SearchResultDto};

use super::example::{assert_reads, strings, Check};
use super::extensions::{accepted_type, extends_crowbar};

pub const CHECKS: &[Check] = &[
    ("search_results.json", |example| {
        assert_reads(example, found());
    }),
    ("home.json", |example| {
        assert_reads(example, home());
    }),
    ("collection_detail.json", |example| {
        assert_reads(example, collection());
    }),
];

fn media(icon: &str) -> MediaDto {
    MediaDto {
        icon: Some(icon.into()),
        banner: Some(String::new()),
    }
}

fn found() -> Vec<SearchResultDto> {
    vec![crowbar(), jira(), blender()]
}

fn crowbar() -> SearchResultDto {
    SearchResultDto {
        namespace: "github.com/char2cs/crowbar".into(),
        name: "Crowbar".into(),
        description: "Many coding agents, one window".into(),
        tags: strings(["developer-tools"]),
        media: Some(media("https://example.com/crowbar.png")),
        versions: strings(["stable"]),
        compatible_os: strings(["darwin/arm64", "linux/amd64"]),
        provenance: Some("installed".into()),
        installed: true,
        known: true,
        stars: Some(1240),
        source: None,
        origin: Some("declared".into()),
        confidence: None,
        extends: None,
        accepts: None,
        host_confidence: None,
    }
}

fn jira() -> SearchResultDto {
    SearchResultDto {
        namespace: "github.com/acme/crowbar-jira".into(),
        name: "Jira".into(),
        description: "Jira issues beside every chat".into(),
        tags: strings(["quiver-ext-crowbar"]),
        media: Some(media("")),
        versions: strings(["v0.3.0"]),
        compatible_os: strings(["darwin/arm64", "linux/amd64"]),
        provenance: Some("seen".into()),
        installed: false,
        known: true,
        stars: Some(57),
        source: Some("github".into()),
        origin: Some("declared".into()),
        confidence: None,
        extends: None,
        accepts: None,
        host_confidence: None,
    }
}

fn blender() -> SearchResultDto {
    SearchResultDto {
        namespace: "github.com/acme/blender".into(),
        name: "Blender".into(),
        description: "3D creation suite".into(),
        tags: strings(["graphics"]),
        media: Some(media("")),
        versions: strings(["v5.1.0"]),
        compatible_os: strings(["darwin/arm64", "windows/arm64"]),
        provenance: Some("seen".into()),
        installed: false,
        known: true,
        stars: None,
        source: Some("github".into()),
        origin: Some("inferred".into()),
        confidence: Some("medium".into()),
        extends: None,
        accepts: None,
        host_confidence: Some("high".into()),
    }
}

fn home() -> HomeDto {
    HomeDto {
        shelves: Some(vec![HomeShelfDto {
            id: "popular".into(),
            title: "Popular".into(),
            refreshed_at: Some("2026-12-23T12:00:00Z".into()),
            arrows: Some(found()),
        }]),
        refreshing: Some(false),
    }
}

fn member(namespace: &str) -> CollectionArrowDto {
    CollectionArrowDto {
        namespace: namespace.into(),
        resolved: false,
        name: None,
        description: None,
        media: Some(CollectionMediaDto {
            icon: Some(String::new()),
            banner: Some(String::new()),
        }),
        extends: None,
        accepts: None,
        origin: None,
        confidence: None,
        host_confidence: None,
    }
}

fn collection() -> CollectionDetailDto {
    CollectionDetailDto {
        namespace: "github.com/acme/collection".into(),
        name: "Acme".into(),
        description: Some("Everything Acme makes".into()),
        url: Some("https://acme.example".into()),
        maintainers: strings(["acme"]),
        tags: strings(["acme"]),
        media: Some(CollectionMediaDto::default()),
        arrows: vec![
            CollectionArrowDto {
                resolved: true,
                name: Some("Crowbar".into()),
                description: Some("Many coding agents, one window".into()),
                accepts: Some(vec![accepted_type("extension", "Extension", "Extensions")]),
                origin: Some("declared".into()),
                ..member("github.com/char2cs/crowbar@stable")
            },
            CollectionArrowDto {
                resolved: true,
                name: Some("Jira".into()),
                description: Some("Jira issues beside every chat".into()),
                extends: Some(extends_crowbar()),
                origin: Some("declared".into()),
                ..member("github.com/acme/crowbar-jira@stable")
            },
            CollectionArrowDto {
                resolved: true,
                name: Some("Found".into()),
                description: Some("Has no manifest of its own".into()),
                origin: Some("inferred".into()),
                confidence: Some("medium".into()),
                host_confidence: Some("high".into()),
                ..member("github.com/acme/found@stable")
            },
            member("github.com/acme/gone@stable"),
        ],
        followed: true,
    }
}
