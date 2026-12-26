use std::sync::{Arc, LazyLock};

use image::{Rgba, RgbaImage};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::fontdb::Database;
use resvg::usvg::{Options, Tree};

use crate::pictures::decoding::embedded::embedded_pictures;

static FONTS: LazyLock<Arc<Database>> = LazyLock::new(|| {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    Arc::new(fonts)
});
const WRITING: &[u8] = b"<text";
const LONGEST_SIDE: f32 = 4096.0;

pub(crate) struct Drawing {
    tree: Tree,
}

impl Drawing {
    pub(crate) fn read(svg: &[u8]) -> Option<Self> {
        let mut options = Options {
            image_href_resolver: embedded_pictures(),
            ..Options::default()
        };
        if svg.windows(WRITING.len()).any(|part| part == WRITING) {
            options.fontdb = FONTS.clone();
        }
        Tree::from_data(svg, &options)
            .inspect_err(|error| log::warn!("an SVG was not read: {error}"))
            .ok()
            .map(|tree| Self { tree })
    }

    pub(crate) fn at_its_own_size(&self) -> Option<RgbaImage> {
        self.scaled(1.0)
    }

    pub(crate) fn over(
        &self,
        (width, height): (u32, u32),
    ) -> Option<RgbaImage> {
        let own = self.tree.size();
        let across = width as f32 / own.width();
        let down = height as f32 / own.height();
        self.scaled(across.max(down))
    }

    fn scaled(
        &self,
        scale: f32,
    ) -> Option<RgbaImage> {
        let own = self.tree.size();
        let longest = own.width().max(own.height());
        let scale = scale.min(LONGEST_SIDE / longest);
        let [width, height] =
            [own.width(), own.height()].map(|side| (side * scale).round().max(1.0) as u32);
        let mut pixels = Pixmap::new(width, height)?;
        let turned = Transform::from_scale(scale, scale);
        resvg::render(&self.tree, turned, &mut pixels.as_mut());
        let mut picture = RgbaImage::new(width, height);
        for (pixel, drawn) in picture.pixels_mut().zip(pixels.pixels()) {
            let color = drawn.demultiply();
            *pixel = Rgba([color.red(), color.green(), color.blue(), color.alpha()]);
        }
        Some(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><path fill="#f00" fill-opacity=".5" d="M0 0h100v50H0z"/></svg>"##;

    #[test]
    fn a_drawing_covers_the_frame_on_both_sides() {
        let drawing = Drawing::read(WIDE.as_bytes()).unwrap();
        assert_eq!(drawing.over((14, 14)).unwrap().dimensions(), (28, 14));
        assert_eq!(drawing.over((40, 14)).unwrap().dimensions(), (40, 20));
        assert_eq!(drawing.at_its_own_size().unwrap().dimensions(), (100, 50));
    }

    #[test]
    fn a_drawing_of_any_size_is_drawn_within_the_longest_side() {
        let huge = WIDE.replace("viewBox", r#"width="30000" height="30000" viewBox"#);
        let drawing = Drawing::read(huge.as_bytes()).unwrap();
        assert_eq!(
            drawing.at_its_own_size().unwrap().dimensions(),
            (4096, 4096)
        );
        assert_eq!(drawing.over((14, 14)).unwrap().dimensions(), (14, 14));
        let strip = WIDE.replace("0 0 100 50", "0 0 100000 1");
        let drawing = Drawing::read(strip.as_bytes()).unwrap();
        assert_eq!(drawing.over((14, 14)).unwrap().dimensions(), (4096, 1));
    }

    #[test]
    fn a_see_through_colour_keeps_its_own_value() {
        let drawing = Drawing::read(WIDE.as_bytes()).unwrap();
        let picture = drawing.at_its_own_size().unwrap();
        assert_eq!(picture.get_pixel(50, 25), &Rgba([255, 0, 0, 128]));
    }
}
