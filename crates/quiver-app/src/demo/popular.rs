use quiver_state::domain::{Home, HomeShelf, SearchEntry};

use super::library::DemoLibrary;
use super::pictures;

const FEATURED: &str = "QUIVER_DEMO_FEATURED";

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
        tags: tags.iter().map(|tag| (*tag).into()).collect(),
        icon: pictures::own_icon(slug),
        banner: pictures::own_banner(slug),
        versions: vec!["v1".into()],
        known: true,
        stars: Some(0),
        ..SearchEntry::default()
    }
}

pub(super) fn arrows() -> Vec<SearchEntry> {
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

fn featured_from_the_library() -> Option<SearchEntry> {
    let slug = std::env::var(FEATURED).ok()?;
    let namespace = format!("github.com/rabbyte/{slug}");
    let records = DemoLibrary::of_the_boards().records;
    let row = records.into_iter().find(|row| row.namespace == namespace)?;
    Some(SearchEntry {
        namespace: row.namespace,
        name: row.name,
        description: row.description,
        tags: row.tags,
        icon: row.icon,
        banner: row.banner,
        versions: vec![row.version],
        installed: true,
        known: true,
        ..SearchEntry::default()
    })
}

pub fn home() -> Home {
    let shelf = HomeShelf {
        id: "popular".into(),
        title: "Popular".into(),
        refreshed_at: Some("2026-12-25T00:00:00Z".into()),
        arrows: featured_from_the_library()
            .into_iter()
            .chain(arrows())
            .collect(),
    };
    Home {
        shelves: vec![shelf],
        refreshing: false,
    }
}
