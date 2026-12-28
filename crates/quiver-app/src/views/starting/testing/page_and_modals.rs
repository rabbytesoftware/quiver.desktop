use gpui::prelude::*;
use gpui::{div, AnyView, Context, Entity, TestAppContext, VisualTestContext, Window};
use gpui_component::Root;

use super::ModalsOf;
use crate::model::AppModel;
use crate::views::refused::tell_refusals_here;

pub struct PageAndModals {
    page: AnyView,
    modals: Entity<ModalsOf>,
}

impl PageAndModals {
    pub fn in_a_window(
        page: impl Into<AnyView>,
        app: Entity<AppModel>,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        let page = page.into();
        let told = app.clone();
        let modals = cx.new(|cx| {
            cx.observe(&app, |_, _, cx| cx.notify()).detach();
            ModalsOf(app)
        });
        let (_, window) = cx.add_window_view(|window, cx| {
            let shown = cx.new(|_| Self { page, modals });
            tell_refusals_here(&told, window, cx);
            Root::new(shown, window, cx)
        });
        window.update(|window, _| window.activate_window());
        window.run_until_parked();
        window
    }
}

impl Render for PageAndModals {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let modals = div().absolute().inset_0().child(self.modals.clone());
        div().size_full().child(self.page.clone()).child(modals)
    }
}
