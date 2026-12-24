use std::sync::Arc;

use gpui::{point, size, Bounds, Corners, Pixels, RenderImage, Rgba, Window};
use image::{Frame, RgbaImage};
use quiver_theme::gradient::{self, Fill, Raster};

const ROWS_PER_SHAPE: u32 = 8;
const CHANNEL_MAX: f64 = 255.0;

struct Drawn {
    fill: Fill,
    shape: u32,
    image: Arc<RenderImage>,
}

#[derive(Default)]
pub(super) struct Wash {
    drawn: Option<Drawn>,
}

impl Wash {
    pub(super) fn paint(
        &mut self,
        wash: &Fill,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        if let Fill::Solid(color) = wash {
            self.discard(window);
            window.paint_quad(gpui::fill(bounds, color_of(*color)));
            return;
        }
        let Some(image) = self.image(wash, bounds, window) else {
            return;
        };
        let grown = with_its_border_outside(bounds, &image);
        if let Err(error) = window.paint_image(grown, Corners::default(), image, 0, false) {
            log::warn!("the window's gradient could not be painted: {error}");
        }
    }

    fn image(
        &mut self,
        wash: &Fill,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) -> Option<Arc<RenderImage>> {
        let area = [bounds.size.width, bounds.size.height].map(f64::from);
        let shape = Raster::rows_for(area) / ROWS_PER_SHAPE;
        let kept = self.drawn.as_ref();
        if let Some(kept) = kept.filter(|kept| kept.shape == shape && kept.fill == *wash) {
            return Some(kept.image.clone());
        }
        self.discard(window);
        let raster = Raster::of(wash, area);
        let (width, height) = (raster.width(), raster.height());
        let pixels = RgbaImage::from_raw(width, height, raster.into_bgra())?;
        let image = Arc::new(RenderImage::new([Frame::new(pixels)]));
        self.drawn = Some(Drawn {
            fill: wash.clone(),
            shape,
            image: image.clone(),
        });
        Some(image)
    }

    fn discard(
        &mut self,
        window: &mut Window,
    ) {
        let dropped = self.drawn.take().map(|old| window.drop_image(old.image));
        if let Some(Err(error)) = dropped {
            log::warn!("the old gradient stayed in the image atlas: {error}");
        }
    }
}

pub(super) fn color_of(color: gradient::Rgba) -> Rgba {
    let [r, g, b] = color
        .channels()
        .map(|channel| (channel / CHANNEL_MAX) as f32);
    Rgba {
        r,
        g,
        b,
        a: color.alpha() as f32,
    }
}

fn with_its_border_outside(
    bounds: Bounds<Pixels>,
    image: &RenderImage,
) -> Bounds<Pixels> {
    let border = Raster::BORDER as f32;
    let inner = image.size(0).map(|side| side.0 as f32 - 2.0 * border);
    let texel = size(
        bounds.size.width / inner.width * border,
        bounds.size.height / inner.height * border,
    );
    Bounds {
        origin: bounds.origin - point(texel.width, texel.height),
        size: size(
            bounds.size.width + texel.width * 2.0,
            bounds.size.height + texel.height * 2.0,
        ),
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::*;

    #[test]
    fn the_border_texels_land_outside_the_window() {
        let image = RenderImage::new([Frame::new(RgbaImage::new(4, 6))]);
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(100.0), px(200.0)));
        let wanted = Bounds::new(point(px(-50.0), px(-50.0)), size(px(200.0), px(300.0)));
        assert_eq!(with_its_border_outside(bounds, &image), wanted);
    }

    #[test]
    fn a_see_through_colour_keeps_its_opacity() {
        let found = color_of(gradient::Rgba::new([255.0, 0.0, 0.0], 0.5));
        let wanted = Rgba {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 0.5,
        };
        assert_eq!(found, wanted);
    }
}
