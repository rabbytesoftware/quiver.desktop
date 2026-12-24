use gpui::prelude::*;
use gpui::{
    canvas, radians, size, App, Bounds, Hsla, Pixels, SharedString, TransformationMatrix, Window,
};

use crate::pictures::icon_name::IconName;

const DEFAULT_SIZE: f32 = 16.0;

#[derive(Debug, Clone, IntoElement)]
pub struct Icon {
    name: IconName,
    size: Pixels,
    color: Option<Hsla>,
    rotation: f32,
    is_mirrored: bool,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: DEFAULT_SIZE.into(),
            color: None,
            rotation: 0.0,
            is_mirrored: false,
        }
    }

    pub fn size(
        mut self,
        size: impl Into<Pixels>,
    ) -> Self {
        self.size = size.into();
        self
    }

    pub fn color(
        mut self,
        color: Hsla,
    ) -> Self {
        self.color = Some(color);
        self
    }

    pub fn rotate(
        mut self,
        radians: f32,
    ) -> Self {
        self.rotation = radians;
        self
    }

    pub fn mirrored(
        mut self,
        is_mirrored: bool,
    ) -> Self {
        self.is_mirrored = is_mirrored;
        self
    }

    fn placed(
        &self,
        bounds: Bounds<Pixels>,
        window: &Window,
    ) -> TransformationMatrix {
        if self.rotation == 0.0 && !self.is_mirrored {
            return TransformationMatrix::unit();
        }
        let across = match self.is_mirrored {
            true => -1.0,
            false => 1.0,
        };
        let centre = bounds.center().scale(window.scale_factor());
        TransformationMatrix::unit()
            .translate(centre)
            .rotate(radians(self.rotation))
            .scale(size(across, 1.0))
            .translate(centre.map(|side| side * -1.0))
    }
}

impl RenderOnce for Icon {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let side = self.size;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let color = self.color.unwrap_or_else(|| window.text_style().color);
                let turn = self.placed(bounds, window);
                paint_mask(self.name.path().into(), bounds, turn, color, window, cx);
            },
        )
        .size(side)
        .flex_none()
    }
}

pub(crate) fn paint_mask(
    path: SharedString,
    bounds: Bounds<Pixels>,
    turn: TransformationMatrix,
    color: Hsla,
    window: &mut Window,
    cx: &App,
) {
    if let Err(error) = window.paint_svg(bounds, path.clone(), turn, color, cx) {
        log::warn!("{path} could not be painted: {error}");
    }
}
