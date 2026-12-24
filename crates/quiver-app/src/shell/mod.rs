mod mock_indicator;
mod outlet;
mod toast;
mod window_look;
mod worn;

use gpui::prelude::*;
use gpui::{div, px, AnyView, Context, Entity, Render, Window};
use quiver_state::shell::SidebarSide;
use quiver_theme::{FontFamily, TypeScale};
use quiver_ui::ActiveQuiver;

use crate::model::{AppModel, Route};
use crate::views::console::ConsoleDock;
use crate::views::remote::CommandPalette;
use crate::views::settings::DevMock;
use crate::views::sidebar::Sidebar;

use toast::toast;

pub use window_look::{system_mode, WindowLook};

pub struct AppShell {
    app: Entity<AppModel>,
    look: Entity<WindowLook>,
    sidebar: Entity<Sidebar>,
    console: Entity<ConsoleDock>,
    palette: Entity<CommandPalette>,
    page: Option<(Route, AnyView)>,
}

impl AppShell {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let look = cx.new(|cx| WindowLook::new(app.clone(), window, cx));
        let sidebar = cx.new(|cx| Sidebar::new(app.clone(), window, cx));
        let console = cx.new(|cx| ConsoleDock::new(app.clone(), window, cx));
        let palette = cx.new(|cx| CommandPalette::new(app.clone(), window, cx));
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        cx.observe_global::<DevMock>(|_, cx| cx.notify()).detach();
        Self {
            app,
            look,
            sidebar,
            console,
            palette,
            page: None,
        }
    }

    fn page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyView {
        let route = self.app.read(cx).route().clone();
        if let Some((_, view)) = self.page.as_ref().filter(|(shown, _)| *shown == route) {
            return view.clone();
        }
        if !matches!(route, Route::Search { .. }) {
            window.blur();
        }
        let view = outlet::page_for(&route, &self.app, window, cx);
        self.page = Some((route, view.clone()));
        view
    }

    fn page_column(
        &self,
        page: AnyView,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let app = self.app.read(cx);
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(cx.quiver().palette.pane)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .pt(px(app.titlebar_inset()))
                    .child(page),
            )
            .children(mock_indicator::mock_indicator(app, cx))
            .child(self.console.clone())
    }
}

impl Render for AppShell {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::e2e_bridge::frame_painted();
        #[cfg(feature = "e2e-bridge")]
        crate::e2e_bridge::signal(&format!("route:{}", self.app.read(cx).route().path()));
        let page = self.page(window, cx);
        let column = self.page_column(page, cx);
        let app = self.app.read(cx);
        let root = div()
            .size_full()
            .flex()
            .when(app.shell.sidebar_side == SidebarSide::Right, |root| {
                root.flex_row_reverse()
            })
            .relative()
            .text_color(cx.quiver().palette.foreground)
            .font_family(FontFamily::Sans.family())
            .text_size(px(TypeScale::BODY))
            .children(self.look.read(cx).paint())
            .child(self.sidebar.clone())
            .child(column)
            .children(app.modals.views().cloned())
            .child(self.palette.clone())
            .children(app.toast().map(|(kind, text)| toast(kind, text, window)));
        #[cfg(feature = "e2e-bridge")]
        let root = root.child(crate::e2e_bridge::settle_marker());
        root
    }
}
