#[cfg(test)]
mod away_tests;
mod flying;
mod frame;
#[cfg(test)]
mod measured;
mod mock_indicator;
#[cfg(test)]
mod on_glass_tests;
mod outlet;
mod painted_side;
mod peeking;
mod pointer_watch;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;
mod toast;
mod window_look;
mod worn;

use gpui::prelude::*;
use gpui::{
    div, px, relative, AnyView, Context, Entity, FocusHandle, MouseButton, Point, Render, Window,
};
use quiver_platform::window::MAIN_WINDOW;
use quiver_state::shell::KeyboardPlace;
use quiver_state::sidebar::ResizeDrag;
use quiver_theme::{FontFamily, TypeScale};
use quiver_ui::{has_open_modal, is_behind_an_alert, ActiveQuiver, FlightLayer, KeepsPlace};

use crate::bridge::observe_store;
use crate::demo::Scenario;
use crate::model::{AppModel, Route};
use crate::views::carried_arrow::CarriedArrow;
use crate::views::console::ConsoleDock;
use crate::views::grid_page::disconnected;
use crate::views::refused::tell_refusals_here;
use crate::views::sidebar::{HostsRail, Sidebar};
use crate::window::buttons_of;

use toast::{toast, ToastKeyboard};

pub use frame::page_card_corners;
pub use pointer_watch::PointerWatch;
pub use window_look::{system_mode, WindowLook};

const PAGE: &str = "page";
const WHOLE: &str = "window";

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
    toast_keyboard: ToastKeyboard,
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
        tell_refusals_here(&app, window, cx);
        observe_store(cx, app.read(cx).services.clone().status.store());
        cx.observe_global::<Scenario>(|_, cx| cx.notify()).detach();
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
            toast_keyboard: ToastKeyboard::new(cx),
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
        self.app.read(cx).page_scroll.set_offset(Point::default());
        let view = outlet::page_for(&route, &self.app, window, cx);
        self.page = Some((route, view.clone()));
        view
    }

    fn row_left_on_page(
        &mut self,
        arrow: &CarriedArrow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sidebar.update(cx, |sidebar, cx| {
            sidebar.leave_on_page(arrow, window, cx);
        });
    }

    fn follow_toast(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if has_open_modal(window, cx) || is_behind_an_alert(window, cx) {
            return;
        }
        let shown = self.app.read(cx).toast_lifetime();
        self.toast_keyboard.follow(shown, window, cx);
    }

    fn page_column(
        &self,
        page: AnyView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let column = div().keeps_place(PAGE, window, cx);
        let app = self.app.read(cx);
        let page = match app.is_core_missing_on_the_page() {
            true => disconnected(&self.app, cx).into_any_element(),
            false => page.into_any_element(),
        };
        column
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .pt(px(app.titlebar_inset()))
                    .on_drop(cx.listener(Self::row_left_on_page))
                    .child(page)
                    .child(FlightLayer::new(app.flight.clone())),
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
        crate::e2e_bridge::frame_painted(window, MAIN_WINDOW.title);
        #[cfg(feature = "e2e-bridge")]
        crate::e2e_bridge::signal(&format!("route:{}", self.app.read(cx).route().path()));
        self.app.read(cx).flight.begin_frame(window, cx);
        let page = self.page(window, cx);
        self.follow_keyboard(window, cx);
        self.follow_toast(window, cx);
        let frame = self.frame(page, window, cx);
        let frame = frame.keeps_place(WHOLE, window, cx).before_every_group();
        self.time_toast(window, cx);
        let app = self.app.read(cx);
        let root = div()
            .size_full()
            .relative()
            .capture_any_mouse_down(cx.listener(Self::end_the_flight))
            .on_mouse_move(cx.listener(Self::follow_pointer))
            .on_drag_move(cx.listener(Self::resize))
            .capture_any_mouse_up(cx.listener(Self::let_go))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::let_go))
            .text_color(cx.quiver().palette.foreground)
            .font_family(FontFamily::Sans.family())
            .text_size(px(TypeScale::BODY))
            .line_height(relative(TypeScale::LINE))
            .child(Self::exit_listener(cx))
            .child(frame)
            .children(app.modals.views().cloned())
            .children(toast(&self.app, &self.toast_keyboard.close, window, cx));
        #[cfg(feature = "e2e-bridge")]
        let root = root.child(crate::e2e_bridge::settle_marker());
        root
    }
}
