use quiver_state::theme::Scheme;

use crate::model::Route;

pub fn parse(spec: &str) -> Option<Route> {
    let (kind, rest) = spec.split_once(':').unwrap_or((spec, ""));
    Some(match kind {
        "recommended" => Route::Recommended,
        "library" => Route::Library,
        "collections" => Route::Collections,
        "collection" => Route::Collection { id: rest.into() },
        "search" => Route::Search { query: rest.into() },
        "settings" => Route::Settings {
            tab: match rest {
                "appearance" => quiver_state::settings::SettingsTab::Appearance,
                "engine" => quiver_state::settings::SettingsTab::Engine,
                "developer" => quiver_state::settings::SettingsTab::Developer,
                _ => quiver_state::settings::SettingsTab::General,
            },
        },
        "remote" => Route::Remote,
        "arrow" => Route::Arrow {
            namespace: arrow_target(rest).0.into(),
        },
        "arrow-app" => Route::Arrow {
            namespace: super::screens::APP_NAMESPACE.into(),
        },
        _ => return None,
    })
}

/// `<namespace>[:settings|:methods]`: the arrow and the modal to open on it.
fn arrow_target(rest: &str) -> (&str, Option<&str>) {
    match rest.rsplit_once(':') {
        Some((ns, modal @ ("settings" | "methods"))) => (ns, Some(modal)),
        _ => (rest, None),
    }
}

/// The modal the `arrow:<ns>:<modal>` route asks the arrow page to open.
pub fn arrow_modal_from_environment() -> Option<&'static str> {
    let spec = std::env::var("QUIVER_DEMO_ROUTE").ok()?;
    let (kind, rest) = spec.split_once(':')?;
    match (kind == "arrow").then(|| arrow_target(rest).1).flatten()? {
        "methods" => Some("methods"),
        _ => Some("settings"),
    }
}

pub fn scheme_from_environment() -> Option<Scheme> {
    match std::env::var("QUIVER_DEMO_THEME").ok()?.as_str() {
        "dark" => Some(Scheme::Dark),
        "light" => Some(Scheme::Light),
        _ => None,
    }
}

/// `QUIVER_DEMO_SIDEBAR=<left|right>[:<width>]`: the sidebar's side and width, for checking how a page lays out
/// beside a wide sidebar or with the sidebar under the traffic lights' side of the window.
pub fn sidebar_from_environment() -> Option<(quiver_state::shell::SidebarSide, Option<f64>)> {
    parse_sidebar(&std::env::var("QUIVER_DEMO_SIDEBAR").ok()?)
}

fn parse_sidebar(spec: &str) -> Option<(quiver_state::shell::SidebarSide, Option<f64>)> {
    let (side, width) = match spec.split_once(':') {
        Some((side, width)) => (side, width.parse::<f64>().ok()),
        None => (spec, None),
    };
    let side = match side {
        "left" => quiver_state::shell::SidebarSide::Left,
        "right" => quiver_state::shell::SidebarSide::Right,
        _ => return None,
    };
    Some((side, width))
}

/// The route the environment asks for, if any.
pub fn from_environment() -> Option<Route> {
    parse(&std::env::var("QUIVER_DEMO_ROUTE").ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sidebar_spec_names_a_side_and_an_optional_width() {
        use quiver_state::shell::SidebarSide::{Left, Right};
        assert_eq!(parse_sidebar("right:320"), Some((Right, Some(320.))));
        assert_eq!(parse_sidebar("left"), Some((Left, None)));
        assert_eq!(parse_sidebar("up"), None);
    }

    #[test]
    fn names_map_to_routes() {
        assert_eq!(parse("library"), Some(Route::Library));
        assert_eq!(
            parse("search:rust"),
            Some(Route::Search {
                query: "rust".into()
            })
        );
        assert_eq!(
            parse("collection:github.com/a/b"),
            Some(Route::Collection {
                id: "github.com/a/b".into()
            })
        );
        assert_eq!(
            parse("arrow:github.com/a/b:methods"),
            Some(Route::Arrow {
                namespace: "github.com/a/b".into()
            })
        );
        assert_eq!(arrow_target("github.com/a/b:settings").1, Some("settings"));
        assert_eq!(arrow_target("github.com/a/b").1, None);
        assert_eq!(parse("nope"), None);
    }
}
