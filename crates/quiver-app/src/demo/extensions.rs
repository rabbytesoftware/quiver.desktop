use quiver_state::domain::{AcceptedType, Extends, SearchEntry};

pub const APP: &str = "github.com/rabbyte/minecraft";
const MOD: &str = "mod";
const WORLD: &str = "world";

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
    vec![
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
    ]
}
