//! Maps `quiver_state::tile` models onto the one `quiver_ui::Tile`. Every screen that lists arrows
//! (Home, Search, Library, Collections, Collection, Recommended) builds its tiles here.

mod launch;

use gpui::{App, Entity};
use quiver_state::library::ListedArrow;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{
    build_tile, RevealFacts, TileArt, TileBadgeKind, TileInput, TileKind, TileModel,
};
use quiver_ui::{
    CardArt, Tile, TileArtKind, TileBadge, TileReveal, TileSize, TileStart, TileStatus,
};

use crate::model::{AppModel, Route};
use crate::views::starting;

fn status(kind: &TileBadgeKind) -> TileStatus {
    match kind {
        TileBadgeKind::Running => TileStatus::Running,
        TileBadgeKind::NeedsAttention => TileStatus::Detached,
        TileBadgeKind::Updating => TileStatus::Updating,
        TileBadgeKind::Stopping => TileStatus::Stopping,
        TileBadgeKind::Uninstalling => TileStatus::Uninstalling,
        TileBadgeKind::Installing => TileStatus::Installing,
        TileBadgeKind::Update => TileStatus::UpdateAvailable,
        TileBadgeKind::Installed => TileStatus::Installed,
        TileBadgeKind::NotInstalled => TileStatus::NotInstalled,
        TileBadgeKind::Custom(_) => TileStatus::Custom,
    }
}

pub fn shelf_input(listed: &ListedArrow) -> TileInput {
    TileInput {
        reveal: RevealFacts {
            text: listed.found.versions.last().cloned().unwrap_or_default(),
            ..RevealFacts::default()
        },
        ..TileInput::from_listed(listed)
    }
}

/// A tile for `input`. `screen` namespaces the e2e id: `<screen>.tile.<namespace>`. It must be unique per shelf
/// (`home.recents`, `home.library`): it also keys the tile's hover state, so two tiles of one arrow would
/// otherwise lift together.
pub fn tile(
    screen: &str,
    input: &TileInput,
    size: TileSize,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    // A row that assumes Start (it has no manifest) gets it only once its manifest says there is something to run.
    let gated;
    let input = if input.start_label.is_some() && input.kind == TileKind::Arrow {
        gated = TileInput {
            start_label: launch::launch_of(bare_namespace(&input.namespace), app, cx).flatten(),
            ..input.clone()
        };
        &gated
    } else {
        input
    };
    let model = build_tile(input);
    let reveal = reveal(&input.reveal, app, cx);
    tile_from_model(screen, &model, &input.name, size, app, cx).reveal(reveal)
}

/// The strip's line: `<held> · <text>`, or `<text>` alone.
fn reveal(
    facts: &RevealFacts,
    app: &Entity<AppModel>,
    cx: &App,
) -> TileReveal {
    let text = match facts.held_as {
        Some(key) if !facts.text.is_empty() => format!("{} · {}", app.read(cx).t(key), facts.text),
        Some(key) => app.read(cx).t(key),
        None => facts.text.clone(),
    };
    TileReveal {
        text: text.into(),
        os: facts.os,
        stars: facts.stars.map(|n| compact(n).into()),
    }
}

/// `Intl.NumberFormat(…, { notation: 'compact' })` for the stars: 950, 1.2K, 34K, 1.5M.
fn compact(n: u64) -> String {
    let scaled = |v: f64, unit: &str| {
        if v < 10. {
            let s = format!("{v:.1}");
            format!("{}{unit}", s.trim_end_matches(".0"))
        } else {
            format!("{}{unit}", v.floor())
        }
    };
    match n {
        0..=999 => n.to_string(),
        1_000..=999_999 => scaled(n as f64 / 1e3, "K"),
        1_000_000..=999_999_999 => scaled(n as f64 / 1e6, "M"),
        _ => scaled(n as f64 / 1e9, "B"),
    }
}

fn tile_from_model(
    screen: &str,
    model: &TileModel,
    name: &str,
    size: TileSize,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let t = |key| app.read(cx).t(key);
    let card = |drawn: &quiver_state::tile::DrawnArt| CardArt {
        initial: drawn.initial.clone().into(),
        name: drawn.name.clone().into(),
        publisher: drawn.publisher.clone().into(),
        hue: drawn.hue,
    };
    let art = match &model.art {
        TileArt::Banner { drawn, .. } => TileArtKind::Banner(card(drawn)),
        TileArt::Drawn(drawn) => TileArtKind::Drawn(card(drawn)),
    };
    let badge = model.badge.as_ref().map(|b| {
        let label = match &b.kind {
            TileBadgeKind::Custom(text) => text.clone(),
            _ => b.label().map(t).unwrap_or_default(),
        };
        TileBadge::new(status(&b.kind), label)
    });
    let namespace = model.namespace.clone();
    let id = format!("{screen}-tile-{namespace}");
    let banner = match &model.art {
        TileArt::Banner { url, .. } => Some(gpui::SharedString::from(url.clone())),
        TileArt::Drawn(_) => None,
    };
    let page = bare_namespace(&namespace).to_owned();
    let mut tile = Tile::new(gpui::SharedString::from(id), page.clone(), art)
        .media(banner, model.icon.clone().map(Into::into))
        .size(size)
        .caption(model.caption.clone())
        .badge(badge)
        .probe(format!("{screen}.tile.{page}"), name.to_owned());
    if let Some(hover) = &model.hover {
        tile = tile.hover(
            hover.title.clone(),
            hover.tags.iter().cloned().map(Into::into).collect(),
        );
    }
    if let Some(action) = model.hover_action {
        let app = app.clone();
        tile = tile.start(Some(TileStart::new(t(action.label), move |_, _, cx| {
            starting::run(&app, &namespace, action.kind, cx);
        })));
    }
    let app = app.clone();
    tile.on_click(move |_, _, cx| {
        let route = Route::Arrow {
            namespace: page.clone(),
        };
        app.update(cx, |m, cx| m.navigate(route, cx));
    })
}
