use quiver_state::domain::QUIVER_DESKTOP_NAMESPACE;
use quiver_state::namespace::name_in;
use quiver_state::search::AppInField;
use quiver_state::settings::SettingsTab;
use quiver_state::theme::Scheme;
use quiver_theme::Mode;

use crate::model::{ArrowDialog, Route};

const FIRST_LAUNCH: &str = "first-launch";
const DIALOGS: [(&str, ArrowDialog); 3] = [
    (":settings", ArrowDialog::Settings),
    (":variables", ArrowDialog::Variables),
    (":inspect", ArrowDialog::Inspect),
];

pub fn parse(spec: &str) -> Option<Route> {
    let (kind, rest) = spec.split_once(':').unwrap_or((spec, ""));
    Some(match kind {
        FIRST_LAUNCH if rest == "arrow" => Route::arrow(QUIVER_DESKTOP_NAMESPACE),
        FIRST_LAUNCH => Route::FirstLaunch,
        "recommended" => Route::Recommended,
        "library" => Route::Library,
        "downloads" => Route::Downloads,
        "collections" => Route::Collections,
        "collection" => Route::Collection { id: rest.into() },
        "extensions" => Route::Extensions {
            app: AppInField {
                namespace: rest.into(),
                name: name_in(rest).into(),
                icon: None,
                accepts: Vec::new(),
            },
            words: String::new(),
        },
        "search" => Route::Search { query: rest.into() },
        "settings" => Route::Settings {
            tab: match rest {
                "appearance" => SettingsTab::Appearance,
                "engine" => SettingsTab::Engine,
                "developer" => SettingsTab::Developer,
                _ => SettingsTab::General,
            },
        },
        "remote" => Route::Settings {
            tab: SettingsTab::Remote,
        },
        "arrow" => Route::arrow(arrow_and_dialog(rest).0),
        _ => return None,
    })
}

fn arrow_and_dialog(asked: &str) -> (&str, Option<ArrowDialog>) {
    DIALOGS
        .iter()
        .find_map(|(ending, dialog)| Some((asked.strip_suffix(ending)?, Some(*dialog))))
        .unwrap_or((asked, None))
}

pub fn dialog_from_environment() -> Option<ArrowDialog> {
    let spec = std::env::var("QUIVER_DEMO_ROUTE").ok()?;
    arrow_and_dialog(spec.strip_prefix("arrow:")?).1
}

pub fn never_answers() -> bool {
    std::env::var_os("QUIVER_DEMO_NO_ANSWER").is_some()
}

pub fn scheme_from_environment() -> Option<Scheme> {
    match std::env::var("QUIVER_DEMO_THEME").ok()?.as_str() {
        "dark" => Some(Scheme::Dark),
        "light" => Some(Scheme::Light),
        _ => None,
    }
}

pub fn system_from_environment() -> Option<Mode> {
    match std::env::var("QUIVER_DEMO_THEME").ok()?.as_str() {
        "auto-dark" => Some(Mode::Dark),
        "auto-light" => Some(Mode::Light),
        _ => None,
    }
}

pub fn sidebar_from_environment() -> Option<(quiver_state::shell::SidebarSide, Option<f64>)> {
    parse_sidebar(&std::env::var("QUIVER_DEMO_SIDEBAR").ok()?)
}

pub fn asks_for_first_launch() -> bool {
    std::env::var("QUIVER_DEMO_ROUTE").is_ok_and(|spec| spec.starts_with(FIRST_LAUNCH))
}

pub fn hides_the_strip() -> bool {
    std::env::var("QUIVER_DEMO_STRIP").is_ok_and(|strip| strip == "none")
}

pub fn asks_for_hosts() -> bool {
    std::env::var_os("QUIVER_DEMO_HOSTS").is_some()
}

pub fn folder_from_environment() -> Option<String> {
    std::env::var("QUIVER_DEMO_FOLDER").ok()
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
        assert_eq!(parse("downloads"), Some(Route::Downloads));
        let app = AppInField {
            namespace: "github.com/a/b".into(),
            name: "b".into(),
            icon: None,
            accepts: Vec::new(),
        };
        let words = String::new();
        assert_eq!(
            parse("extensions:github.com/a/b"),
            Some(Route::Extensions { app, words })
        );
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
        assert_eq!(parse("first-launch"), Some(Route::FirstLaunch));
        assert_eq!(
            parse("first-launch:arrow"),
            Some(Route::arrow(QUIVER_DESKTOP_NAMESPACE))
        );
        assert_eq!(parse("nope"), None);
    }

    #[test]
    fn a_dialog_of_an_arrow_is_named_after_it() {
        const ARROW: &str = "github.com/a/b";
        for (asked, dialog) in [
            ("github.com/a/b", None),
            ("github.com/a/b:settings", Some(ArrowDialog::Settings)),
            ("github.com/a/b:variables", Some(ArrowDialog::Variables)),
            ("github.com/a/b:inspect", Some(ArrowDialog::Inspect)),
        ] {
            assert_eq!(arrow_and_dialog(asked), (ARROW, dialog), "{asked}");
            let route = parse(&format!("arrow:{asked}"));
            assert_eq!(route, Some(Route::arrow(ARROW)), "{asked}");
        }
    }
}
