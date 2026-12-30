use quiver_state::domain::{AcceptedType, Extends, SearchEntry, LOCAL_CONNECTION_ID};
use quiver_state::persistence::ArrowCatalogRecord;

pub const APP: &str = "github.com/rabbyte/minecraft";
const MOD: &str = "mod";
const WORLD: &str = "world";

const INSTALLED: &str = "QUIVER_DEMO_EXTENSIONS";
const MORE: [(&str, &str, &str); 2] = [
    ("spark", "spark", "Finds what makes the server slow."),
    (
        "simple-voice-chat",
        "Simple Voice Chat",
        "Talk to whoever stands near you.",
    ),
];

pub fn accepts() -> Vec<AcceptedType> {
    let accepted = |key: &str, label: &str| AcceptedType {
        key: key.into(),
        label: label.into(),
        plural: format!("{label}s"),
    };
    vec![accepted(MOD, "Mod"), accepted(WORLD, "World")]
}

fn extension(
    slug: &str,
    name: &str,
    description: &str,
    kind: &str,
    stars: u64,
) -> SearchEntry {
    SearchEntry {
        namespace: format!("github.com/blockworks/{slug}"),
        name: name.into(),
        description: description.into(),
        versions: vec!["v1.0.0".into(), "v1.2.0".into()],
        known: true,
        stars: Some(stars),
        source: Some("github.com".into()),
        extends: Some(Extends {
            namespace: APP.into(),
            extension_type: kind.into(),
        }),
        ..SearchEntry::default()
    }
}

pub fn pool() -> Vec<SearchEntry> {
    let more = MORE.map(|(slug, name, description)| extension(slug, name, description, MOD, 1));
    let mut pool = vec![
        extension(
            "world-map",
            "World Map",
            "A live map of the world in the browser.",
            MOD,
            412,
        ),
        extension(
            "better-biomes",
            "Better Biomes and Structures for Very Large Survival Servers",
            "More than eighty biomes, with structures of their own.",
            MOD,
            96,
        ),
        extension("sky-islands", "Sky Islands", "", WORLD, 0),
    ];
    pool.extend(more);
    pool
}

pub fn records() -> Vec<ArrowCatalogRecord> {
    pool().into_iter().map(record_of).collect()
}

pub fn installed() -> Vec<ArrowCatalogRecord> {
    match std::env::var_os(INSTALLED) {
        Some(_) => records(),
        None => Vec::new(),
    }
}

fn record_of(found: SearchEntry) -> ArrowCatalogRecord {
    ArrowCatalogRecord {
        connection_id: LOCAL_CONNECTION_ID.into(),
        namespace: found.namespace,
        name: found.name,
        description: found.description,
        version: found.versions.last().cloned().unwrap_or_default(),
        extends: found.extends,
        parent: Some(APP.into()),
        ..ArrowCatalogRecord::default()
    }
}
