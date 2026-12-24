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
    let lit = Mode::lit_at(&model.route().path());
    let sidebar_width = model
        .shell
        .shown_width(f64::from(f32::from(window.viewport_size().width)));
    let tabs = Mode::ALL.map(|mode| tab_of(mode, sidebar, cx));
    let app = sidebar.app.clone();
    let bar = ModeBar::new(
        BAR,
        sidebar_width as f32 - 2.0 * MARGIN_X,
        tabs.into(),
        move |index, _, cx| {
            let Some(mode) = Mode::ALL.get(index) else {
                return;
            };
            app.update(cx, |app, cx| app.navigate(route_of(*mode), cx));
        },
    )
    .still(sidebar.is_resting(cx))
    .selected(Mode::ALL.iter().position(|mode| Some(*mode) == lit));
    div().flex_none().px(px(MARGIN_X)).pb(px(BELOW)).child(bar)
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};
    use quiver_theme::Mode;

    use crate::demo::testing::demo_app;
    use crate::model::Route;
    use crate::views::sidebar::testing::{open, press, shown};
    use crate::window::testing::wear;

    fn is_any_lit(cx: &mut VisualTestContext) -> bool {
        cx.debug_bounds("mode-pill").is_some()
    }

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

    #[gpui::test]
    async fn only_the_page_of_a_tab_lights_it(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        cx.update(|cx| wear(cx, Mode::Light));
        app.update(cx, |app, cx| {
            let id = "github.com/acme/picks".into();
            app.navigate(Route::Collection { id }, cx);
        });
        let (_, cx) = shown(&app, cx);
        assert!(cx.debug_bounds("sidebar.mode.discover").is_some());
        assert!(!is_any_lit(cx));
        press("sidebar.mode.library", cx);
        assert!(is_any_lit(cx));
    }
}
