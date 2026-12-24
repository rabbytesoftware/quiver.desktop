use quiver_state::domain::ArrowState::{
    Detached, Draining, Installing, Outdated, Ready, Removed, Running, Stopping, Uninstalling,
    Updating,
};

use super::row::{row, Row};

pub fn rows() -> Vec<Row> {
    vec![
        row(
            "A Very Long Name for One Arrow That Does Not Fit on Its Card",
            "a-very-long-repository-name-for-one-arrow",
            "v0.1.0-nightly.20261223",
            Outdated,
            "A description that is longer than a card is wide, so that it has to end somewhere before its last word.",
            None,
        ),
        row(
            "Caddy",
            "caddy",
            "v2.8.4",
            Updating,
            "Automatic-HTTPS reverse proxy.",
            None,
        ),
        row(
            "Factorio Headless",
            "factorio",
            "v2.0.28",
            Ready,
            "Headless Factorio server for co-op games.",
            None,
        ),
        row(
            "Grafana",
            "grafana",
            "v11.4.0",
            Stopping,
            "Dashboards for the metrics your arrows emit.",
            None,
        ),
        row(
            "Jellyfin",
            "jellyfin",
            "v10.10.3",
            Uninstalling,
            "Media server. Currently being removed.",
            None,
        ),
        Row {
            banner: true,
            ..row(
                "Minecraft Server",
                "minecraft",
                "v1.21.4",
                Running,
                "Vanilla Minecraft dedicated server with automatic world backups.",
                Some("2026-11-09T10:00:00Z"),
            )
        },
        row(
            "NATS",
            "nats",
            "v2.10.24",
            Draining,
            "Message broker. Draining connections before shutdown.",
            None,
        ),
        row(
            "Pixelmon Asset Pack",
            "pixelmon-assets",
            "v9.2.1",
            Ready,
            "Texture and model assets. A package — there is nothing to run.",
            None,
        ),
        row(
            "Plex",
            "plex",
            "v1.41.3",
            Removed,
            "Removed from disk; the entry survives until the catalog prunes it.",
            None,
        ),
        row(
            "PostgreSQL",
            "postgres",
            "v17.2",
            Ready,
            "PostgreSQL 17 with the timescale extension preinstalled.",
            Some("2026-11-08T10:00:00Z"),
        ),
        row(
            "Redis",
            "redis",
            "v7.4.1",
            Installing,
            "Redis 7 keystore.",
            None,
        ),
        row(
            "Syncthing",
            "syncthing",
            "v1.28.1",
            Detached,
            "Running, but the daemon lost track of the process it started.",
            Some("2026-11-07T10:00:00Z"),
        ),
        row(
            "Terraria Server",
            "terraria",
            "v1.4.4.9",
            Outdated,
            "tModLoader-compatible Terraria dedicated server.",
            None,
        ),
        row(
            "Valheim Server",
            "valheim",
            "v0.218.15",
            Ready,
            "Dedicated Valheim server. Linux only — no macOS build is published upstream.",
            None,
        ),
    ]
}
