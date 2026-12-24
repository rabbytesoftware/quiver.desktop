use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Window};
use quiver_state::downloads::current_share;
use quiver_state::sidebar::Mode;
use quiver_ui::{IconName, ModeBar, ModeTab};

use super::Sidebar;
use crate::model::{AppModel, Route};

const BAR: &str = "sidebar.modes";
const MARGIN_X: f32 = 8.0;
const BELOW: f32 = 6.0;

fn route_of(mode: Mode) -> Route {
    match mode {
        Mode::Discover => Route::Home,
        Mode::Library => Route::Library,
        Mode::Downloads => Route::Downloads,
    }
}

fn lit_at(route: &Route) -> Option<Mode> {
    Mode::ALL.into_iter().find(|mode| route_of(*mode) == *route)
}

fn downloading(app: &AppModel) -> Option<f32> {
    if !app.first_launch.is_over() {
        return None;
    }
    let services = &app.services;
    services.downloads.read(&services.host.id(), current_share)
}

fn tab_of(
    mode: Mode,
    sidebar: &Sidebar,
    cx: &App,
) -> ModeTab {
    let app = sidebar.app.read(cx);
    let label = app.t(mode.label());
    match mode {
        Mode::Discover => ModeTab::new(
            "sidebar.mode.discover",
            label,
            IconName::Compass,
            IconName::CompassFill,
        ),
        Mode::Library => ModeTab::new(
            "sidebar.mode.library",
            label,
            IconName::Books,
            IconName::BooksFill,
        ),
        Mode::Downloads => ModeTab::new(
            "sidebar.mode.downloads",
            label,
            IconName::ArrowLineDown,
            IconName::ArrowLineDownFill,
        )
        .progress(downloading(app)),
    }
}

pub(super) fn modes(
    sidebar: &Sidebar,
    window: &Window,
    cx: &Context<Sidebar>,
) -> Div {
    let model = sidebar.app.read(cx);
    let lit = lit_at(model.route());
    let sidebar_width = model
        .shell
        .shown_width(f64::from(f32::from(window.viewport_size().width)));
    let modes = Mode::offered_by(&model.services.host);
    let selected = modes.iter().position(|mode| Some(*mode) == lit);
    let tabs = modes.iter().map(|mode| tab_of(*mode, sidebar, cx));
    let tabs = tabs.collect();
    let app = sidebar.app.clone();
    let go = move |index: usize, _: &mut Window, cx: &mut App| {
        let Some(mode) = modes.get(index) else {
            return;
        };
        app.update(cx, |app, cx| app.navigate(route_of(*mode), cx));
    };
    let bar_width = sidebar_width as f32 - 2.0 * MARGIN_X;
    let bar = ModeBar::new(BAR, bar_width, tabs, go)
        .still(sidebar.is_resting(cx))
        .selected(selected);
    div().flex_none().px(px(MARGIN_X)).pb(px(BELOW)).child(bar)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_core_client::NewRoute;
    use quiver_state::settings::SettingsTab;

    use super::*;
    use crate::demo::testing::demo_app;
    use crate::views::showing::is_shown;
    use crate::views::sidebar::testing::{open, press, shown};
    use crate::window::testing::wear;

    #[gpui::test]
    async fn each_mode_opens_its_page(cx: &mut TestAppContext) {
        let (app, _, cx) = open(cx).await;
        for (tab, page) in [
            ("sidebar.mode.library", Route::Library),
            ("sidebar.mode.downloads", Route::Downloads),
            ("sidebar.mode.discover", Route::Home),
        ] {
            press(tab, cx);
            assert_eq!(app.read_with(cx, |app, _| app.route().clone()), page);
        }
    }

    #[test]
    fn only_the_page_of_a_tab_lights_it() {
        let general = SettingsTab::General;
        for (route, lit) in [
            (Route::Home, Some(Mode::Discover)),
            (Route::Library, Some(Mode::Library)),
            (Route::Downloads, Some(Mode::Downloads)),
            (Route::Recommended, None),
            (Route::Collections, None),
            (Route::Collection { id: "a/b".into() }, None),
            (Route::Settings { tab: general }, None),
            (Route::arrow("github.com/a/b"), None),
        ] {
            assert_eq!(lit_at(&route), lit, "{route:?}");
        }
    }

    #[gpui::test]
    async fn the_tab_of_the_page_is_drawn_lit_in_the_sidebar(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        cx.update(|cx| wear(cx, quiver_theme::Mode::Light));
        app.update(cx, |app, cx| {
            let id = "github.com/acme/picks".into();
            app.navigate(Route::Collection { id }, cx);
        });
        let (_, cx) = shown(&app, cx);
        assert!(cx.debug_bounds("sidebar.mode.discover").is_some());
        assert!(cx.debug_bounds("mode-pill").is_none());
        press("sidebar.mode.library", cx);
        assert!(cx.debug_bounds("mode-pill").is_some());
    }

    #[gpui::test]
    async fn a_host_without_downloads_has_no_tab_for_them(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        cx.update(|cx| wear(cx, quiver_theme::Mode::Light));
        let host = app.read_with(cx, |app, _| app.services.host.clone());
        host.lose(NewRoute::Downloads).await;
        let (_, window) = shown(&app, cx);
        let is_there = ["discover", "library", "downloads"]
            .map(|mode| is_shown(window, &format!("sidebar.mode.{mode}")));
        assert_eq!(is_there, [true, true, false]);
    }
}
