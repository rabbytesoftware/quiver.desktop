mod launch;

use gpui::{App, Entity};
use quiver_state::library::ListedArrow;
use quiver_state::namespace::bare_namespace;
use quiver_state::tile::{
    build_tile, RevealFacts, TileArt, TileBadgeKind, TileInput, TileKind, TileModel,
};
use quiver_ui::{Badge, BadgeTone, GlyphKind, System, Tile, TileAction, TileArt as Art, TileStrip};

use crate::model::{AppModel, Route};
use crate::views::starting;

pub const COMPACT_WIDTH: f32 = 213.0;

fn badge(
    kind: &TileBadgeKind,
    id: &str,
    label: String,
) -> Badge {
    let badge = Badge::new(label);
    let glyph = match kind {
        TileBadgeKind::Running => GlyphKind::Running,
        TileBadgeKind::NeedsAttention => GlyphKind::NeedsAttention,
        TileBadgeKind::Update => GlyphKind::UpdateAvailable,
        TileBadgeKind::Updating
        | TileBadgeKind::Stopping
        | TileBadgeKind::Uninstalling
        | TileBadgeKind::Installing => GlyphKind::Busy,
        TileBadgeKind::Installed | TileBadgeKind::NotInstalled | TileBadgeKind::Custom(_) => {
            return badge;
        }
    };
    let tone = match glyph {
        GlyphKind::NeedsAttention => BadgeTone::Attention,
        _ => BadgeTone::Plain,
    };
    badge
        .tone(tone)
        .glyph(gpui::SharedString::from(format!("{id}-glyph")), glyph)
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

fn with_known_start(
    input: &TileInput,
    app: &Entity<AppModel>,
    cx: &App,
) -> TileInput {
    if input.start_label.is_none() || input.kind != TileKind::Arrow {
        return input.clone();
    }
    TileInput {
        start_label: launch::launch_of(input, app, cx).flatten(),
        ..input.clone()
    }
}

pub fn tile(
    screen: &str,
    input: &TileInput,
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let model = build_tile(&with_known_start(input, app, cx));
    let tile = tile_from_model(screen, &model, &input.name, width, app, cx);
    tile.strip(strip(&model, &input.reveal, app, cx))
}

fn strip(
    model: &TileModel,
    facts: &RevealFacts,
    app: &Entity<AppModel>,
    cx: &App,
) -> TileStrip {
    let text = match facts.held_as {
        Some(key) if !facts.text.is_empty() => format!("{} · {}", app.read(cx).t(key), facts.text),
        Some(key) => app.read(cx).t(key),
        None => facts.text.clone(),
    };
    let stars = facts.stars.map(|count| compact(count).into());
    TileStrip::new(art(model).arrow_icon(), text)
        .systems(systems(facts), None)
        .stars(stars)
}

fn systems(facts: &RevealFacts) -> Vec<System> {
    let supported = facts.os.unwrap_or_default();
    [System::Linux, System::MacOs, System::Windows]
        .into_iter()
        .zip(supported)
        .filter_map(|(system, is_supported)| is_supported.then_some(system))
        .collect()
}

fn art(model: &TileModel) -> Art {
    let (drawn, banner) = match &model.art {
        TileArt::Banner { url, drawn } => (drawn, Some(url.clone().into())),
        TileArt::Drawn(drawn) => (drawn, None),
    };
    Art::new(
        drawn.name.clone(),
        drawn.publisher.clone(),
        drawn.initial.clone(),
        f32::from(drawn.hue),
    )
    .banner(banner)
    .icon(model.icon.clone().map(Into::into))
}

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
    width: f32,
    app: &Entity<AppModel>,
    cx: &App,
) -> Tile {
    let t = |key| app.read(cx).t(key);
    let namespace = model.namespace.clone();
    let page = bare_namespace(&namespace).to_owned();
    let id = format!("{screen}-tile-{namespace}");
    let badge = model.badge.as_ref().map(|b| {
        let label = match &b.kind {
            TileBadgeKind::Custom(text) => text.clone(),
            _ => b.label().map(t).unwrap_or_default(),
        };
        badge(&b.kind, &id, label)
    });
    let mut tile = Tile::new(
        gpui::SharedString::from(id),
        page.clone(),
        width,
        art(model),
    )
    .caption(model.caption.clone())
    .badge(badge)
    .probe(format!("{screen}.tile.{page}"), name.to_owned());
    if let Some(action) = model.hover_action {
        let app = app.clone();
        tile = tile.action(Some(TileAction::new(t(action.label), move |_, _, cx| {
            starting::run(&app, &namespace, action.kind, cx);
        })));
    }
    let app = app.clone();
    tile.on_click(move |_, _, cx| {
        let route = Route::arrow(page.clone());
        app.update(cx, |m, cx| m.navigate(route, cx));
    })
}

#[cfg(test)]
mod tests {
    use gpui::prelude::*;
    use gpui::{point, px, Context, Modifiers, TestAppContext, Window};
    use quiver_state::arrow_details::RunState;
    use quiver_state::core_api::Method;

    use super::*;
    use crate::views::starting::testing::{core_app, GAME, STOP_GAME};

    const WIDTH: f32 = 200.;

    struct OneTile {
        app: Entity<AppModel>,
    }

    impl Render for OneTile {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let input = TileInput {
                user_installed: true,
                state: Some(RunState::Detached),
                ..TileInput::arrow(GAME, "Game")
            };
            tile("test", &input, WIDTH, &self.app, cx)
        }
    }

    #[gpui::test]
    async fn the_button_acts_on_the_version_shown_and_the_card_opens_its_page(
        cx: &mut TestAppContext
    ) {
        let (app, core) = core_app(cx);
        let shown = app.clone();
        let (_, window) = cx.add_window_view(move |_, _| OneTile { app: shown });
        window.run_until_parked();
        window.simulate_mouse_move(point(px(30.), px(60.)), None, Modifiers::none());
        let action = format!("test-tile-{GAME}-action");
        let button = window.debug_bounds(action.leak()).expect("the button");
        window.simulate_click(button.center(), Modifiers::none());
        core.wait_call(Method::Post, STOP_GAME).await;
        let route = |window: &gpui::VisualTestContext| {
            app.read_with(window, |model, _| model.route().clone())
        };
        assert_eq!(route(window), Route::Home);
        window.simulate_click(point(px(30.), px(60.)), Modifiers::none());
        let page = Route::arrow(bare_namespace(GAME));
        assert_eq!(route(window), page);
    }
}
