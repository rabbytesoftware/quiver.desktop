use std::collections::{BTreeMap, HashSet};
use std::sync::{Mutex, OnceLock, PoisonError};

use gpui::{App, Entity};
use quiver_state::arrow_details::actions::launch_label;
use quiver_state::arrow_details::from_detail::facts_from_detail;
use quiver_state::i18n::en::arrow;
use quiver_state::i18n::Key;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::tile::TileInput;

use crate::model::AppModel;

const STORAGE_KEY: &str = "tile.launch.v2";

#[derive(Default)]
struct Cache {
    loaded: bool,
    known: BTreeMap<String, String>,
    asked: HashSet<String>,
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

fn ask_again(key: &str) {
    let mut cache = cache().lock().unwrap_or_else(PoisonError::into_inner);
    cache.asked.remove(key);
}

fn label_of(word: &str) -> Option<Key> {
    match word {
        "start" => Some(arrow::ACTION_START),
        "open" => Some(arrow::ACTION_OPEN),
        _ => None,
    }
}

fn key_of(
    host: &str,
    input: &TileInput,
) -> String {
    format!("{host} {} {}", input.namespace, input.version)
}

pub fn launch_of(
    input: &TileInput,
    app: &Entity<AppModel>,
    cx: &App,
) -> Option<Option<Key>> {
    let (services, handle) = {
        let m = app.read(cx);
        (m.services.clone(), m.handle().clone())
    };
    let host = services.host.id();
    let key = key_of(&host, input);
    let (api, store) = (services.api.clone(), services.key_value.clone());
    let mut c = cache().lock().unwrap_or_else(PoisonError::into_inner);
    if !c.loaded {
        c.loaded = true;
        if let Ok(Some(text)) = store.get(STORAGE_KEY) {
            c.known = serde_json::from_str(&text).unwrap_or_default();
        }
    }
    let known = c.known.get(&key).map(|w| label_of(w));
    if !c.asked.insert(key.clone()) {
        return known;
    }
    drop(c);
    let namespace = input.namespace.clone();
    let job = handle.spawn(async move {
        let platform = quiver_platform::platform_key();
        let pinned = api.pin().await;
        if pinned.host != host {
            ask_again(&key);
            return None;
        }
        let detail = fetch_arrow_detail(pinned.api.as_ref(), &namespace)
            .await
            .ok()?;
        let facts = facts_from_detail(&detail, &platform);
        let word = match facts.lifecycle.as_ref().filter(|l| !l.execute.is_empty()) {
            None => "none",
            Some(l) if launch_label(Some(l)) == arrow::ACTION_OPEN => "open",
            Some(_) => "start",
        };
        let mut c = cache().lock().unwrap_or_else(PoisonError::into_inner);
        let changed = c.known.insert(key, word.to_owned()).as_deref() != Some(word);
        if changed {
            if let Ok(text) = serde_json::to_string(&c.known) {
                store.set(STORAGE_KEY, &text).ok();
            }
        }
        Some(changed)
    });
    let app = app.clone();
    cx.spawn(async move |cx| {
        if let Ok(Some(true)) = job.await {
            app.update(cx, |_, cx| cx.notify()).ok();
        }
    })
    .detach();
    known
}

#[cfg(test)]
mod tests {
    use quiver_state::tile::RevealFacts;

    use super::*;

    #[test]
    fn what_a_card_says_never_changes_the_version_it_is_known_by() {
        let card = TileInput {
            version: "v2".into(),
            ..TileInput::arrow("github.com/acme/game@stable", "Game")
        };
        let said = TileInput {
            reveal: RevealFacts {
                text: "v3".into(),
                ..RevealFacts::default()
            },
            ..card.clone()
        };
        let expected = "local github.com/acme/game@stable v2";
        for input in [card, said] {
            assert_eq!(key_of("local", &input), expected);
        }
    }
}
