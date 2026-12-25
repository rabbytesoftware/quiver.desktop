use quiver_state::domain::ArrowState;

pub struct Row {
    pub name: &'static str,
    pub slug: &'static str,
    pub version: &'static str,
    pub state: ArrowState,
    pub description: &'static str,
    pub used: Option<&'static str>,
    pub banner: bool,
    pub tags: &'static [&'static str],
}

pub const fn row(
    name: &'static str,
    slug: &'static str,
    version: &'static str,
    state: ArrowState,
    description: &'static str,
    used: Option<&'static str>,
) -> Row {
    Row {
        name,
        slug,
        version,
        state,
        description,
        used,
        banner: false,
        tags: tags_of(slug),
    }
}

const fn tags_of(slug: &str) -> &'static [&'static str] {
    match slug.as_bytes() {
        b"minecraft" => &["game", "server", "java"],
        b"valheim" | b"factorio" | b"terraria" | b"rust-dedicated" | b"satisfactory" => {
            &["game", "server"]
        }
        b"pixelmon-assets" => &["assets", "package"],
        b"postgres" | b"redis" => &["database", "service"],
        b"caddy" | b"nats" => &["network", "service"],
        b"grafana" => &["observability", "service"],
        b"syncthing" => &["storage", "service"],
        _ => &["media", "service"],
    }
}
