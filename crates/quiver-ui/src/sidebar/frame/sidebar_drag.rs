use gpui::{Context, Empty, IntoElement, Render, Window};

#[derive(Debug, Clone, Copy)]
pub struct SidebarDrag;

impl Render for SidebarDrag {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        Empty
    }
}
