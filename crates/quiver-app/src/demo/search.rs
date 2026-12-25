use quiver_state::domain::{DiscoveryProvider, DiscoverySummary, SearchEntry};
use quiver_state::search::{matches_query, SearchAsk};
use quiver_state::store::{SearchJob, SearchStore};

use super::stage::Stage;
use super::{extensions, pictures};

const PICTURED: &str = "github.com/rabbyte/minecraft";

fn entry(
    namespace: &str,
    name: &str,
    description: &str,
    tags: &[&str],
    held: bool,
    stars: u64,
) -> SearchEntry {
    let is_pictured = namespace == PICTURED;
    SearchEntry {
        namespace: namespace.into(),
        name: name.into(),
        description: description.into(),
        tags: tags.iter().map(|t| (*t).into()).collect(),
        icon: is_pictured.then(pictures::icon).flatten(),
        banner: is_pictured.then(pictures::banner),
        versions: vec!["v1".into()],
        compatible_os: vec![],
        provenance: None,
        installed: held,
        known: true,
        stars: Some(stars),
        source: Some("github.com".into()),
        origin: None,
        confidence: None,
        ..SearchEntry::default()
    }
}

fn pool() -> Vec<SearchEntry> {
    vec![
        SearchEntry {
            accepts: extensions::accepts(),
            ..entry(
                "github.com/rabbyte/minecraft",
                "Minecraft Server",
                "Vanilla Minecraft dedicated server with automatic world backups.",
                &["game", "server", "java"],
                true,
                870,
            )
        },
        entry(
            "github.com/rabbyte/valheim",
            "Valheim Server",
            "Dedicated Valheim server. Linux only — no macOS build is published upstream.",
            &["game", "server"],
            true,
            280,
        ),
        entry(
            "github.com/rabbyte/factorio",
            "Factorio Headless",
            "Headless Factorio server for co-op games.",
            &["game", "server"],
            true,
            260,
        ),
        entry(
            "github.com/rabbyte/terraria",
            "Terraria Server",
            "tModLoader-compatible Terraria dedicated server.",
            &["game", "server"],
            true,
            300,
        ),
        entry(
            "github.com/rabbyte/rust-dedicated",
            "Rust Dedicated Server",
            "Dedicated server for Rust, with Oxide mod support.",
            &["game", "server"],
            true,
            310,
        ),
        entry(
            "github.com/rabbyte/satisfactory",
            "Satisfactory Server",
            "Dedicated server for Satisfactory.",
            &["game", "server"],
            true,
            200,
        ),
        entry(
            "github.com/aetherforge/terraria-server",
            "Terraria Server",
            "Dedicated Terraria server with world autosave and a TShock plugin loader.",
            &["game", "server"],
            false,
            95,
        ),
        entry(
            "github.com/northwind/rust-server",
            "Rust Server",
            "Rust dedicated server with wipe scheduling and Oxide mod support.",
            &["game", "server"],
            false,
            120,
        ),
        entry(
            "github.com/loomlabs/factorio-headless",
            "Factorio Headless",
            "Headless Factorio server with automatic save rotation.",
            &["game", "server", "headless"],
            false,
            240,
        ),
        entry(
            "github.com/quietharbor/valheim-plus-server",
            "Valheim Plus Server",
            "Valheim dedicated server bundled with the ValheimPlus configuration mod.",
            &["game", "server"],
            false,
            150,
        ),
        entry(
            "github.com/pearline/satisfactory-server",
            "Satisfactory Server",
            "Satisfactory dedicated server with blueprint sync.",
            &["game", "server"],
            false,
            60,
        ),
    ]
}

fn answers(
    ask: &SearchAsk,
    entry: &SearchEntry,
) -> bool {
    let app = entry.extends.as_ref().map(|extends| &extends.namespace);
    let is_asked = ask.extends.is_none() || ask.extends.as_ref() == app;
    is_asked && (ask.words.trim().is_empty() || matches_query(entry, &ask.words))
}

fn summary(words: &str) -> DiscoverySummary {
    let provider = |host: &str, ok: bool| DiscoveryProvider {
        host: host.into(),
        ok,
        returned: 0,
        reason: None,
        retry_after: None,
    };
    DiscoverySummary {
        job_id: "demo".into(),
        query: words.into(),
        found: 0,
        verified: 0,
        skipped: 0,
        providers: vec![provider("github.com", true), provider("gitlab.com", false)],
    }
}

pub fn seed(
    store: &SearchStore,
    ask: &SearchAsk,
) {
    store.set_query(ask.clone());
    if ask.extends.is_none() && ask.words.trim().is_empty() {
        return;
    }
    match Stage::from_environment() {
        Stage::Filled => answer(store, ask),
        Stage::Empty => {
            store.set_local(Vec::new());
            store.begin_pass(job());
            store.end_pass(summary(&ask.words));
        }
        Stage::Loading => {
            store.set_local(Vec::new());
            store.begin_pass(job());
        }
        Stage::Failed | Stage::Disconnected => store.set_local_error(),
    }
}

fn job() -> SearchJob {
    SearchJob {
        id: "demo".into(),
        expires_at: "2099-01-01T00:00:00Z".into(),
    }
}

fn answer(
    store: &SearchStore,
    ask: &SearchAsk,
) {
    let (held, open): (Vec<_>, Vec<_>) = pool()
        .into_iter()
        .chain(extensions::pool())
        .filter(|entry| answers(ask, entry))
        .partition(|entry| entry.installed);
    store.set_local(held.clone());
    store.begin_pass(job());
    for entry in open {
        store.receive(entry);
    }
    store.end_pass(summary(&ask.words));
    store.settle(held);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::library::DemoLibrary;
    use crate::demo::popular;

    fn facts(entry: &SearchEntry) -> [String; 3] {
        let SearchEntry {
            namespace,
            name,
            description,
            ..
        } = entry.clone();
        [namespace, name, description]
    }

    #[test]
    fn what_the_search_finds_in_the_library_is_exactly_what_the_library_has() {
        let library: Vec<[String; 3]> = DemoLibrary::of_the_boards()
            .records
            .into_iter()
            .map(|row| [row.namespace, row.name, row.description])
            .collect();
        for entry in pool().into_iter().chain(extensions::pool()) {
            let is_there = library.contains(&facts(&entry));
            assert_eq!(is_there, entry.installed, "{}", entry.namespace);
        }
    }

    #[test]
    fn an_arrow_that_is_popular_too_reads_the_same_in_the_search() {
        let shelves = popular::home().shelves;
        let popular: Vec<SearchEntry> =
            shelves.into_iter().flat_map(|shelf| shelf.arrows).collect();
        let found: Vec<[String; 3]> = pool()
            .iter()
            .filter(|entry| !entry.installed)
            .map(facts)
            .collect();
        for entry in found {
            assert!(
                popular.iter().map(facts).any(|known| known == entry),
                "{entry:?}"
            );
        }
    }
}
