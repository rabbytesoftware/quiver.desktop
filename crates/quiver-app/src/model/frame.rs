use gpui::Context;
use quiver_state::shell::{
    page_inset, KeyboardPlace, PeekZone, ShellSettings, SidebarPresence, SidebarSide, WindowButtons,
};
use quiver_state::sidebar::OverviewEvent;

use super::{save_shell, AppModel};

impl AppModel {
    pub fn titlebar_inset(&self) -> f32 {
        page_inset(
            self.window_buttons,
            self.shell.sidebar_side,
            self.shell.sidebar,
        ) as f32
    }

    pub fn set_window_buttons(
        &mut self,
        buttons: WindowButtons,
        cx: &mut Context<Self>,
    ) {
        if self.window_buttons != buttons {
            self.window_buttons = buttons;
            cx.notify();
        }
    }

    pub fn turn_overview(
        &mut self,
        event: OverviewEvent,
        cx: &mut Context<Self>,
    ) {
        let turned = self.overview.after(event, self.remote_control);
        if self.overview != turned {
            self.overview = turned;
            cx.notify();
        }
    }

    pub fn toggle_sidebar(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.shell.sidebar = self.shell.sidebar.toggled();
        self.close_overview_of_hidden_sidebar(cx);
        self.save_sidebar();
        cx.notify();
    }

    pub fn hide_sidebar(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.shell.sidebar = SidebarPresence::Hidden;
        self.close_overview_of_hidden_sidebar(cx);
        self.save_sidebar();
        cx.notify();
    }

    pub fn put_sidebar_on(
        &mut self,
        side: SidebarSide,
        cx: &mut Context<Self>,
    ) {
        self.shell.set_side(side);
        self.save_sidebar();
        cx.notify();
    }

    pub fn resize_sidebar(
        &mut self,
        width: f64,
        cx: &mut Context<Self>,
    ) {
        self.change_frame(|shell| shell.commit_width(width), cx);
        self.close_overview_of_hidden_sidebar(cx);
    }

    pub fn save_sidebar(&self) {
        save_shell(self.services.key_value.as_ref(), &self.shell);
    }

    pub fn pointer_at(
        &mut self,
        zone: &PeekZone,
        at: (f64, f64),
        keyboard: KeyboardPlace,
        cx: &mut Context<Self>,
    ) {
        if self.overview.is_open() {
            return;
        }
        self.change_frame(
            |shell| shell.sidebar = shell.sidebar.after_pointer(zone, at, keyboard),
            cx,
        );
    }

    pub fn keyboard_at(
        &mut self,
        zone: &PeekZone,
        at: (f64, f64),
        keyboard: KeyboardPlace,
        cx: &mut Context<Self>,
    ) {
        if self.overview.is_open() {
            return;
        }
        self.change_frame(
            |shell| shell.sidebar = shell.sidebar.after_keyboard(zone, at, keyboard),
            cx,
        );
    }

    pub fn page_touched(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.overview.is_open() {
            return self.turn_overview(OverviewEvent::PageClicked, cx);
        }
        self.change_frame(|shell| shell.sidebar = shell.sidebar.after_page_touch(), cx);
    }

    fn close_overview_of_hidden_sidebar(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.shell.sidebar == SidebarPresence::Hidden {
            self.turn_overview(OverviewEvent::SidebarHidden, cx);
        }
    }

    fn change_frame(
        &mut self,
        change: impl FnOnce(&mut ShellSettings),
        cx: &mut Context<Self>,
    ) {
        let before = self.shell;
        change(&mut self.shell);
        if self.shell != before {
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext};

    use super::*;
    use crate::demo::testing::demo_app;
    use crate::model::shell_state;

    fn saved(
        app: &Entity<AppModel>,
        cx: &mut TestAppContext,
    ) -> ShellSettings {
        app.read_with(cx, |app, _| {
            shell_state::load(app.services.key_value.as_ref()).0
        })
    }

    #[gpui::test]
    async fn the_side_and_a_hidden_sidebar_are_kept(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        app.update(cx, |app, cx| {
            app.put_sidebar_on(SidebarSide::Right, cx);
            app.toggle_sidebar(cx);
        });
        let hidden = ShellSettings {
            sidebar_side: SidebarSide::Right,
            sidebar: SidebarPresence::Hidden,
            ..ShellSettings::default()
        };
        assert_eq!(saved(&app, cx), hidden);
    }

    #[gpui::test]
    async fn a_width_is_kept_once_the_resizing_ends(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        app.update(cx, |app, cx| app.resize_sidebar(400.0, cx));
        assert_eq!(saved(&app, cx), ShellSettings::default());
        app.update(cx, |app, _| app.save_sidebar());
        assert_eq!(saved(&app, cx).sidebar_width, 400.0);
    }
}
