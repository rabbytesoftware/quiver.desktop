use gpui::{App, Context, Entity, Window, WindowAppearance};
use quiver_theme::gradient::Conditions;
use quiver_theme::{conditions, Mode, SidebarGlass};
use quiver_ui::{Moment, TintGlide, WindowPaint};

use super::painted_side::painted;
use super::worn::Worn;
use crate::demo::route::system_from_environment;
use crate::model::AppModel;
use crate::services::ArtReader;
use crate::window::Behind;

pub struct WindowLook {
    app: Entity<AppModel>,
    art: Entity<ArtReader>,
    page: String,
    system: Mode,
    window_width: f64,
    glide: TintGlide,
    pub(super) worn: Option<Worn>,
    is_stepping: bool,
}

pub fn system_mode(
    app: &AppModel,
    appearance: WindowAppearance,
) -> Mode {
    let asked = app.demo.then(system_from_environment).flatten();
    asked.unwrap_or_else(|| mode_of(appearance))
}

fn mode_of(appearance: WindowAppearance) -> Mode {
    match appearance {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => Mode::Dark,
        WindowAppearance::Light | WindowAppearance::VibrantLight => Mode::Light,
    }
}

fn width_of(window: &Window) -> f64 {
    f64::from(f32::from(window.viewport_size().width))
}

impl WindowLook {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let art = ArtReader::install(cx);
        cx.observe_in(&app, window, |look, _, window, cx| look.dress(window, cx))
            .detach();
        cx.observe_in(&art, window, |look, _, window, cx| look.dress(window, cx))
            .detach();
        cx.observe_window_appearance(window, |look, window, cx| {
            look.system = system_mode(look.app.read(cx), window.appearance());
            look.dress(window, cx);
        })
        .detach();
        cx.observe_window_bounds(window, |look, window, cx| {
            look.window_width = width_of(window);
            look.dress(window, cx);
        })
        .detach();
        cx.observe_global_in::<Behind>(window, |look, window, cx| look.dress(window, cx))
            .detach();
        let model = app.read(cx);
        let page = model.route().path();
        let glide = TintGlide::resting(model.theme.tint());
        let system = system_mode(model, window.appearance());
        let mut look = Self {
            app,
            art,
            page,
            system,
            window_width: width_of(window),
            glide,
            worn: None,
            is_stepping: false,
        };
        look.dress(window, cx);
        look
    }

    pub fn paint(&self) -> Option<WindowPaint> {
        let worn = self.worn.as_ref()?;
        Some(WindowPaint::new("window-paint", worn.coat.clone()))
    }

    fn mode(
        &self,
        cx: &App,
    ) -> Mode {
        self.app.read(cx).theme.choice.light_or_dark(self.system)
    }

    fn conditions(
        &self,
        cx: &App,
    ) -> Conditions {
        let shell = self.app.read(cx).shell;
        conditions(self.mode(cx), Behind::wanted(cx))
            .with_sidebar(painted(shell.sidebar_side))
            .with_sidebar_width(shell.shown_width(self.window_width) as f32)
    }

    fn dress(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.turn_page(cx);
        self.wear_art(cx);
        let now = Moment::of(cx);
        self.glide.turn_to(self.app.read(cx).theme.tint(), now);
        self.show(window, cx);
    }

    fn turn_page(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let page = self.app.read(cx).route().path();
        if self.page == page {
            return;
        }
        self.page = page;
        self.art.update(cx, |reader, _| reader.forget_failed());
        quiver_ui::forget_failed_pictures(cx);
    }

    fn wear_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let Some(named) = self.app.read(cx).named_art() else {
            return;
        };
        self.art.update(cx, |reader, cx| reader.look_at(&named, cx));
        if let Some(shown) = self.art.read(cx).shown(&named) {
            self.app.update(cx, |app, _| app.theme.wear(shown));
        }
    }

    fn show(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = Moment::of(cx);
        let mode = self.mode(cx);
        let app = self.app.read(cx);
        let (tint, conditions) = (self.glide.tint(now), self.conditions(cx));
        let tokens = app.theme.tokens(tint, mode, conditions);
        let coat = app
            .theme
            .coat(tint, conditions)
            .with_the_page(tokens.pane, conditions.backing());
        let is_docked = app.shell.sidebar.is_docked();
        let rail_glass = SidebarGlass::behind(&coat, conditions);
        let worn = Some(Worn {
            mode,
            tokens,
            coat,
            sidebar_glass: rail_glass.filter(|_| is_docked),
            rail_glass,
        });
        if self.worn != worn {
            self.worn = worn;
            self.put_on(window, cx);
        }
        if self.glide.is_turning(now) && !self.is_stepping {
            self.is_stepping = true;
            cx.on_next_frame(window, Self::step);
        }
    }

    fn put_on(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(worn) = &self.worn {
            quiver_ui::install(cx, worn.mode, Behind::wanted(cx), &worn.tokens);
            quiver_ui::put_on_glass(cx, worn.sidebar_glass, worn.rail_glass);
            window.refresh();
        }
    }

    fn step(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_stepping = false;
        self.show(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use futures_util::future::BoxFuture;
    use gpui::http_client::http::HeaderValue;
    use gpui::http_client::{self, AsyncBody, HttpClient, Request, Response, Url};
    use gpui::prelude::*;
    use gpui::{div, TestAppContext, VisualTestContext};
    use quiver_state::shell::SidebarPresence;
    use quiver_state::theme::{NamedArt, PageArt, Scheme, ThemeMode};
    use quiver_state::tile::hue_for;
    use quiver_theme::gradient::{pages, Backing};
    use quiver_theme::{painted_tokens, Color, Tint, Tokens, WindowCoat};
    use quiver_ui::ActiveQuiver as _;

    use super::*;
    use crate::demo::testing::demo_app;
    use crate::model::Route;

    const NAMESPACE: &str = "github.com/a/b";
    const COLLECTION: &str = "github.com/a/collection";
    const RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 10"><rect width="20" height="10" fill="#f00"/></svg>"##;
    const BACKING: Backing = Backing::Untinted;

    #[derive(Default)]
    struct DownAtFirst {
        asked: AtomicUsize,
    }

    impl HttpClient for DownAtFirst {
        fn type_name(&self) -> &'static str {
            "down-at-first"
        }

        fn user_agent(&self) -> Option<&HeaderValue> {
            None
        }

        fn proxy(&self) -> Option<&Url> {
            None
        }

        fn send(
            &self,
            _: Request<AsyncBody>,
        ) -> BoxFuture<'static, http_client::Result<Response<AsyncBody>>> {
            let is_down = self.asked.fetch_add(1, Ordering::SeqCst) == 0;
            let answer = match is_down {
                true => Err(http_client::anyhow!("the host is down")),
                false => Ok(Response::new(AsyncBody::from(RED))),
            };
            Box::pin(async move { answer })
        }
    }

    struct Host {
        look: Entity<WindowLook>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            div().children(self.look.read(cx).paint())
        }
    }

    async fn open(
        cx: &mut TestAppContext
    ) -> (Entity<AppModel>, Entity<WindowLook>, &mut VisualTestContext) {
        let app = demo_app(cx).await;
        let mode = Mode::Light;
        cx.update(|cx| {
            let tokens = Tokens::neutral(mode, BACKING);
            quiver_ui::install(cx, mode, BACKING, &tokens);
        });
        let model = app.clone();
        let (host, cx) = cx.add_window_view(|window, cx| Host {
            look: cx.new(|cx| WindowLook::new(model, window, cx)),
        });
        let look = host.read_with(cx, |host, _| host.look.clone());
        (app, look, cx)
    }

    fn go(
        app: &Entity<AppModel>,
        page: Route,
        cx: &mut VisualTestContext,
    ) {
        app.update(cx, |app, cx| app.navigate(page, cx));
        cx.run_until_parked();
    }

    fn open_arrow(
        app: &Entity<AppModel>,
        icon: Option<String>,
        cx: &mut VisualTestContext,
    ) {
        let page = Route::Arrow {
            namespace: NAMESPACE.into(),
        };
        let art = NamedArt::Opened(PageArt {
            namespace: NAMESPACE.into(),
            banner: None,
            icon,
        });
        app.update(cx, |app, cx| app.name_art(page.clone(), art, cx));
        go(app, page, cx);
    }

    fn hue_of(namespace: &str) -> Tint {
        Tint::of_hue(f32::from(hue_for(namespace) % 360))
    }

    fn worn_tint(
        app: &Entity<AppModel>,
        cx: &mut VisualTestContext,
    ) -> Tint {
        app.read_with(cx, |app, _| app.theme.tint())
    }

    #[gpui::test]
    async fn auto_wears_what_the_page_names_and_else_the_last_arrow_opened(
        cx: &mut TestAppContext
    ) {
        let (app, _, cx) = open(cx).await;
        go(&app, Route::Library, cx);
        assert_eq!(worn_tint(&app, cx), Tint::UNFOCUSED, "nothing opened yet");
        open_arrow(&app, None, cx);
        assert_eq!(worn_tint(&app, cx), hue_of(NAMESPACE));
        let collection = Route::Collection {
            id: COLLECTION.into(),
        };
        go(&app, collection.clone(), cx);
        assert_eq!(worn_tint(&app, cx), hue_of(NAMESPACE), "not read yet");
        let art = NamedArt::of_collection(COLLECTION, [None, None]);
        app.update(cx, |app, cx| app.name_art(collection, art, cx));
        cx.run_until_parked();
        assert_eq!(worn_tint(&app, cx), hue_of(COLLECTION));
        go(&app, Route::Library, cx);
        assert_eq!(worn_tint(&app, cx), hue_of(NAMESPACE));
    }

    #[gpui::test]
    async fn art_that_failed_is_read_again_when_its_page_is_opened_again(cx: &mut TestAppContext) {
        let host = Arc::new(DownAtFirst::default());
        let client = host.clone();
        cx.update(|cx| cx.set_http_client(client));
        let (app, _, cx) = open(cx).await;
        let icon = Some("https://example.com/icon.svg".to_owned());
        open_arrow(&app, icon.clone(), cx);
        app.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(worn_tint(&app, cx), hue_of(NAMESPACE), "no picture yet");
        assert_eq!(host.asked.load(Ordering::SeqCst), 1);
        go(&app, Route::Library, cx);
        open_arrow(&app, icon, cx);
        let red = Tint::of(Color::from_bytes([255, 0, 0]));
        assert_eq!(worn_tint(&app, cx), red);
        assert_eq!(host.asked.load(Ordering::SeqCst), 2);
    }

    #[gpui::test]
    async fn the_window_keeps_the_backing_it_was_made_with(cx: &mut TestAppContext) {
        let (app, _, cx) = open(cx).await;
        app.update(cx, |app, cx| {
            app.theme.choice.mode = ThemeMode::Manual;
            app.theme.choice.manual.scheme = Scheme::Dark;
            cx.notify();
        });
        cx.run_until_parked();
        let installed = cx.update(|_, cx| *cx.quiver());
        assert_eq!((installed.mode, installed.backing), (Mode::Dark, BACKING));
    }

    #[gpui::test]
    async fn only_a_docked_sidebar_stands_on_the_glass(cx: &mut TestAppContext) {
        let (app, look, cx) = open(cx).await;
        for (sidebar, is_on_glass) in [
            (SidebarPresence::Docked, true),
            (SidebarPresence::Hidden, false),
            (SidebarPresence::Peeking, false),
        ] {
            app.update(cx, |app, cx| {
                app.shell.sidebar = sidebar;
                cx.notify();
            });
            cx.run_until_parked();
            let worn = look.read_with(cx, |look, _| look.worn.clone()).unwrap();
            assert!(worn.rail_glass.is_some(), "{sidebar:?}");
            let wanted = worn.rail_glass.filter(|_| is_on_glass);
            assert_eq!(worn.sidebar_glass, wanted, "{sidebar:?}");
        }
    }

    #[gpui::test]
    async fn manual_takes_the_window_from_the_art_at_once(cx: &mut TestAppContext) {
        let (app, look, cx) = open(cx).await;
        app.update(cx, |app, cx| {
            app.theme.choice.mode = ThemeMode::Manual;
            app.theme.choice.manual.scheme = Scheme::Dark;
            let made = &mut app.theme.choice.manual.look;
            made.field_mut().apply(&pages()[2][3]);
            cx.notify();
        });
        cx.run_until_parked();
        let made = app.read_with(cx, |app, _| app.theme.choice.manual.look.clone());
        let conditions = look.read_with(cx, |look, cx| look.conditions(cx));
        let worn = look.read_with(cx, |look, _| look.worn.clone()).unwrap();
        assert_eq!(worn.mode, Mode::Dark);
        assert_eq!(worn.tokens, painted_tokens(&made, conditions));
        let coat = WindowCoat::painted(&made, conditions);
        assert_eq!(worn.coat, coat.with_the_page(worn.tokens.pane, BACKING));
        assert_eq!(cx.update(|_, cx| cx.quiver().mode), Mode::Dark);
    }
}
