mod frame;
mod mock_indicator;
mod outlet;
mod painted_side;
mod peeking;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
mod toast;
mod window_look;
mod worn;

use gpui::prelude::*;
use gpui::{div, px, AnyView, Context, Entity, FocusHandle, MouseButton, Render, Window};
use quiver_state::shell::KeyboardPlace;
use quiver_state::sidebar::ResizeDrag;
use quiver_theme::{FontFamily, TypeScale};
use quiver_ui::ActiveQuiver;

use crate::model::{AppModel, Route};
use crate::views::console::ConsoleDock;
use crate::views::settings::DevMock;
use crate::views::sidebar::{HostsRail, Sidebar};
use crate::window::buttons_of;

use toast::toast;

pub use frame::top_corners;
pub use window_look::{system_mode, WindowLook};

pub struct AppShell {
    app: Entity<AppModel>,
    look: Entity<WindowLook>,
    sidebar: Entity<Sidebar>,
    rail: Entity<HostsRail>,
    console: Entity<ConsoleDock>,
    sidebar_focus: FocusHandle,
    focused: Option<FocusHandle>,
    keyboard: KeyboardPlace,
    page: Option<(Route, AnyView)>,
    resizing: Option<ResizeDrag>,
}

impl AppShell {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let look = cx.new(|cx| WindowLook::new(app.clone(), window, cx));
        let sidebar = cx.new(|cx| Sidebar::new(app.clone(), window, cx));
        let rail = cx.new(|cx| HostsRail::new(app.clone(), sidebar.clone(), cx));
        let console = cx.new(|cx| ConsoleDock::new(app.clone(), window, cx));
        let sidebar_focus = cx.focus_handle();
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        cx.observe_global::<DevMock>(|_, cx| cx.notify()).detach();
        cx.observe_window_activation(window, |shell, window, cx| shell.time_toast(window, cx))
            .detach();
        cx.observe_window_bounds(window, Self::read_window_buttons)
            .detach();
        Self {
            app,
            look,
            sidebar,
            rail,
            console,
            sidebar_focus,
            focused: None,
            keyboard: KeyboardPlace::Elsewhere,
            page: None,
            resizing: None,
        }
    }

    fn time_toast(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let is_active = window.is_window_active();
        self.app.update(cx, |app, cx| match is_active {
            true => app.toast_is_shown(cx),
            false => app.toast_is_out_of_sight(),
        });
    }

    fn read_window_buttons(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let buttons = buttons_of(window);
        self.app
            .update(cx, |app, cx| app.set_window_buttons(buttons, cx));
    }

    fn page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyView {
        let route = self.app.read(cx).route().clone();
        if let Some((_, view)) = self
            .page
            .as_ref()
            .filter(|(shown, _)| route.is_on_the_page_of(shown))
        {
            return view.clone();
        }
        if !route.is_results() {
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
            .size_full()
            .flex()
            .flex_col()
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
        self.follow_keyboard(window, cx);
        let frame = self.frame(page, window, cx);
        self.time_toast(window, cx);
        let app = self.app.read(cx);
        let root = div()
            .size_full()
            .relative()
            .on_mouse_move(cx.listener(Self::follow_pointer))
            .on_drag_move(cx.listener(Self::resize))
            .capture_any_mouse_up(cx.listener(Self::let_go))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::let_go))
            .text_color(cx.quiver().palette.foreground)
            .font_family(FontFamily::Sans.family())
            .text_size(px(TypeScale::BODY))
            .children(self.look.read(cx).paint())
            .child(Self::exit_listener(cx))
            .child(frame)
            .children(app.modals.views().cloned())
            .children(app.toast().map(|(kind, text)| toast(kind, text, window)));
        #[cfg(feature = "e2e-bridge")]
        let root = root.child(crate::e2e_bridge::settle_marker());
        root
    }
}
