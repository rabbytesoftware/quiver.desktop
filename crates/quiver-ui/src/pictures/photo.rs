use gpui::prelude::*;
use gpui::{
    canvas, div, px, AnyElement, App, Bounds, Corners, DevicePixels, ImageSource, Pixels,
    RenderImage, Resource, Size, Window,
};
use std::sync::Arc;

use crate::pictures::picture_progress::PictureProgress;
use crate::pictures::rasters::raster_cache::RasterCache;

type RasterFn =
    fn(&Resource, Size<DevicePixels>, &mut Window, &mut App) -> Option<Arc<RenderImage>>;

#[derive(IntoElement)]
pub struct Photo {
    source: Option<Resource>,
    corners: Corners<Pixels>,
    stand_in: Option<AnyElement>,
    raster: RasterFn,
}

impl Photo {
    pub fn new(source: impl Into<ImageSource>) -> Self {
        let source = match source.into() {
            ImageSource::Resource(resource) => Some(resource),
            _ => None,
        };
        Self {
            source,
            corners: Corners::default(),
            stand_in: None,
            raster: RasterCache::picture,
        }
    }

    pub(crate) fn is_loaded(
        &self,
        cx: &mut App,
    ) -> bool {
        let source = self.source.as_ref();
        source.is_some_and(|source| RasterCache::holds(source, cx))
    }

    pub(crate) fn progress(
        &self,
        cx: &mut App,
    ) -> PictureProgress {
        if self.is_loaded(cx) {
            return PictureProgress::Shown;
        }
        let source = self.source.as_ref();
        match source.is_none_or(|source| RasterCache::has_failed(source, cx)) {
            true => PictureProgress::Failed,
            false => PictureProgress::Loading,
        }
    }

    pub fn radius(
        self,
        radius: f32,
    ) -> Self {
        self.corners(Corners::all(px(radius)))
    }

    pub fn corners(
        mut self,
        corners: Corners<Pixels>,
    ) -> Self {
        self.corners = corners;
        self
    }

    pub(crate) fn only_moved(mut self) -> Self {
        self.raster = |source, _, _, cx| RasterCache::latest(source, cx);
        self
    }

    pub fn stand_in(
        mut self,
        stand_in: impl IntoElement,
    ) -> Self {
        self.stand_in = Some(stand_in.into_any_element());
        self
    }
}

impl RenderOnce for Photo {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let (corners, raster) = (self.corners, self.raster);
        let is_shown = self.is_loaded(cx);
        let picture = self.source.map(|source| {
            canvas(
                move |bounds, window, cx| {
                    let scale = window.scale_factor();
                    let frame = bounds.size.map(|side| on_the_card(side, scale));
                    raster(&source, frame, window, cx)
                },
                move |bounds, picture, window, _| {
                    let Some(picture) = picture else { return };
                    paint_exact(picture, bounds, corners, window);
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        });
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .when(!is_shown, |layer| layer.children(self.stand_in))
            .children(picture)
    }
}

fn paint_exact(
    picture: Arc<RenderImage>,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    window: &mut Window,
) {
    let scale = window.scale_factor();
    let snapped = |place: Pixels| px(on_the_card(place, scale).0 as f32 / scale);
    let frame = Bounds {
        origin: bounds.origin.map(snapped),
        size: bounds.size.map(snapped),
    };
    let corners = corners.clamp_radii_for_quad_size(frame.size);
    let painted = window.paint_image(frame, corners, picture, 0, false);
    if let Err(error) = painted {
        log::warn!("a picture could not be painted: {error}");
    }
}

fn on_the_card(
    length: Pixels,
    scale: f32,
) -> DevicePixels {
    DevicePixels((f32::from(length) * scale).round() as i32)
}
