use gpui::prelude::*;
use gpui::{div, px, relative, App, SharedString, Window};

use crate::loading::skeleton::Skeleton;
use crate::sidebar::rows::row_look::BORDER;
use crate::sidebar::rows::tree_row::{
    GAP, HEIGHT, LINE, PADDING, PICTURE, ROW_MARGIN_X, ROW_MARGIN_Y, TEXT,
};
use crate::style::active_quiver::ActiveQuiver;

#[derive(IntoElement)]
pub struct RowPlaceholder {
    id: SharedString,
    share: f32,
}

impl RowPlaceholder {
    pub fn new(
        id: impl Into<SharedString>,
        share: f32,
    ) -> Self {
        Self {
            id: id.into(),
            share,
        }
    }
}

impl RenderOnce for RowPlaceholder {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let [of_picture, of_name] = ["picture", "name"].map(|part| format!("{}.{part}", self.id));
        let palette = cx.quiver().palette;
        let wash = palette.on_glass(palette.soft_strong);
        let picture = Skeleton::new(px(PICTURE), px(PICTURE))
            .wash(wash)
            .debug_selector(move || of_picture);
        let name = div()
            .debug_selector(move || of_name)
            .flex()
            .flex_1()
            .items_center()
            .h(px(LINE))
            .child(Skeleton::new(relative(self.share), px(TEXT)).wash(wash));
        div()
            .debug_selector(move || self.id.to_string())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .mx(px(ROW_MARGIN_X))
            .my(px(ROW_MARGIN_Y))
            .px(px(PADDING + BORDER))
            .child(picture)
            .child(name)
    }
}
