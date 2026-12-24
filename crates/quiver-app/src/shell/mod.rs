//! The root view: the sidebar, the page the router points at (with the mock footer under it in demo
//! mode), and on top the modal layer, the command palette and the toasts.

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
    /// The page view and the route it was built for.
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
        // The mock footer names the applied scenario, which the Developer tab's Apply changes.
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
}

impl Render for AppShell {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        crate::e2e_bridge::frame_painted();
        let p = cx.quiver().palette;
        let route = self.app.read(cx).route().clone();
        #[cfg(feature = "e2e-bridge")]
        crate::e2e_bridge::signal(&format!("route:{}", route.path()));
        let side = self.app.read(cx).shell.sidebar_side;
        let page = match &self.page {
            Some((built_for, view)) if *built_for == route => view.clone(),
            _ => {
                // A new page takes the keyboard from whatever had it (a browser moves focus to what was clicked;
                // GPUI leaves it where it was, so typing after clicking a sidebar row still went into the search
                // field). Search itself is reached by typing in that field, which keeps it.
                if !matches!(route, crate::model::Route::Search { .. }) {
                    window.blur();
                }
                let view = outlet::page_for(&route, &self.app, window, cx);
                self.page = Some((route, view.clone()));
                view
            }
        };
        let content = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(p.pane)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    // Clear the traffic lights when the sidebar is not under them (see `titlebar_inset`).
                    .pt(px(self.app.read(cx).titlebar_inset()))
                    .child(page),
            )
            .children(mock_indicator::mock_indicator(self.app.read(cx), cx))
            .child(self.console.clone());
        let rail = self.sidebar.clone();
        let root = div()
            .size_full()
            .flex()
            .when(side == SidebarSide::Right, |d| d.flex_row_reverse())
            .relative()
            .text_color(p.foreground)
            .font_family(FontFamily::Sans.family())
            .text_size(px(TypeScale::BODY))
            .children(self.look.read(cx).paint())
            .child(rail)
            .child(content)
            .children(self.app.read(cx).modals.views().cloned())
            .child(self.palette.clone())
            .children(
                self.app
                    .read(cx)
                    .toast()
                    .map(|(kind, text)| toast(kind, text, window)),
            );
        // The last thing painted in a frame: tells the e2e bridge the frame is complete.
        #[cfg(feature = "e2e-bridge")]
        let root = root.child(crate::e2e_bridge::settle_marker());
        root
    }
}
