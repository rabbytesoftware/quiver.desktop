use quiver_state::domain::{Home, HomeShelf, SearchEntry};

use super::pictures;

fn popular(
    publisher: &str,
    slug: &str,
    name: &str,
    description: &str,
    tags: &[&str],
) -> SearchEntry {
    SearchEntry {
        namespace: format!("github.com/{publisher}/{slug}"),
        name: name.into(),
        description: description.into(),
        icon: pictures::icon_of(slug),
        banner: pictures::banner_of(slug),
        tags: tags.iter().map(|tag| (*tag).into()).collect(),
        versions: vec!["v1".into()],
        known: true,
        stars: Some(0),
        ..SearchEntry::default()
    }
}

fn arrows() -> Vec<SearchEntry> {
    vec![
        popular(
            "aetherforge",
            "terraria-server",
            "Terraria Server",
            "Dedicated Terraria server with world autosave and a TShock plugin loader.",
            &["game", "server"],
        ),
        popular(
            "northwind",
            "rust-server",
            "Rust Server",
            "Rust dedicated server with wipe scheduling and Oxide mod support.",
            &["game", "server"],
        ),
        popular(
            "loomlabs",
            "factorio-headless",
            "Factorio Headless",
            "Headless Factorio server with automatic save rotation.",
            &["game", "server", "headless"],
        ),
        popular(
            "quietharbor",
            "valheim-plus-server",
            "Valheim Plus Server",
            "Valheim dedicated server bundled with the ValheimPlus configuration mod.",
            &["game", "server"],
        ),
        popular(
            "pearline",
            "satisfactory-server",
            "Satisfactory Server",
            "Satisfactory dedicated server with blueprint sync.",
            &["game", "server"],
        ),
        popular(
            "dormant",
            "abandoned-server",
            "Abandoned Server",
            "Advertised by the topic, but its manifest no longer parses.",
            &["server"],
        ),
        popular(
            "sparkdev",
            "mise",
            "Mise",
            "Polyglot tool version manager for your dev environments.",
            &["developer-tools"],
        ),
        popular(
            "hearthchat",
            "matrix-synapse",
            "Synapse",
            "A Matrix homeserver for private, federated chat.",
            &["chat", "server"],
        ),
        popular(
            "pgfleet",
            "pg-bouncer",
            "PgBouncer",
            "Lightweight connection pooler for PostgreSQL.",
            &["database"],
        ),
        popular(
            "loomlabs",
            "valkey",
            "Valkey",
            "Open source, in-memory key value store.",
            &["database"],
        ),
        popular(
            "sparkdev",
            "act-runner",
            "Act Runner",
            "Run your CI workflows on this machine.",
            &["developer-tools"],
        ),
        popular(
            "sparkdev",
            "devbox",
            "Devbox",
            "Reproducible shell environments for every project.",
            &["developer-tools"],
        ),
        popular(
            "pearline",
            "minio",
            "MinIO",
            "S3-compatible object storage for your own machines.",
            &["database", "server"],
        ),
    ]
}

pub fn home() -> Home {
    let shelf = HomeShelf {
        id: "popular".into(),
        title: "Popular".into(),
        refreshed_at: Some("2026-12-25T00:00:00Z".into()),
        arrows: arrows(),
    };
    Home {
        shelves: vec![shelf],
        refreshing: false,
    }
}
