use std::io::Cursor;
use std::sync::Arc;

use image::{ImageFormat, ImageReader};
use resvg::usvg::{ImageHrefResolver, ImageKind};

const LARGEST: u64 = 16 * 1024 * 1024;

pub(crate) fn embedded_pictures() -> ImageHrefResolver<'static> {
    ImageHrefResolver {
        resolve_data: Box::new(|_, bytes, _| {
            let format = format_of(&bytes)?;
            picture_of(format, bytes)
        }),
        resolve_string: Box::new(|_, _| None),
    }
}

fn format_of(bytes: &[u8]) -> Option<ImageFormat> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format();
    let reader = reader.ok()?;
    let format = reader.format()?;
    let (width, height) = reader
        .into_dimensions()
        .inspect_err(|error| log::warn!("a picture in an SVG was not read: {error}"))
        .ok()?;
    if u64::from(width) * u64::from(height) > LARGEST {
        log::warn!("a picture of {width} by {height} in an SVG is too large to be drawn");
        return None;
    }
    Some(format)
}

fn picture_of(
    format: ImageFormat,
    bytes: Arc<Vec<u8>>,
) -> Option<ImageKind> {
    match format {
        ImageFormat::Png => Some(ImageKind::PNG(bytes)),
        ImageFormat::Jpeg => Some(ImageKind::JPEG(bytes)),
        ImageFormat::Gif => Some(ImageKind::GIF(bytes)),
        ImageFormat::WebP => Some(ImageKind::WEBP(bytes)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use crate::pictures::decoding::drawing::Drawing;

    const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
    const NOTHING: Rgba<u8> = Rgba([0, 0, 0, 0]);

    fn file(
        format: image::ImageFormat,
        (width, height): (u32, u32),
    ) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        let picture = RgbaImage::from_pixel(width, height, RED);
        let picture = image::DynamicImage::from(picture).into_rgb8();
        picture.write_to(&mut bytes, format).unwrap();
        bytes.into_inner()
    }

    fn inside(bytes: &[u8]) -> String {
        let written: String = bytes.iter().map(|byte| format!("%{byte:02x}")).collect();
        format!("data:image/png,{written}")
    }

    fn middle_of_an_svg_with(href: &str) -> Rgba<u8> {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><image href="{href}" width="8" height="8"/></svg>"#
        );
        let drawing = Drawing::read(svg.as_bytes()).unwrap();
        *drawing.at_its_own_size().unwrap().get_pixel(4, 4)
    }

    #[test]
    fn a_picture_inside_an_svg_is_drawn() {
        let png = file(image::ImageFormat::Png, (8, 8));
        assert_eq!(middle_of_an_svg_with(&inside(&png)), RED);
    }

    #[test]
    fn an_svg_reads_no_file_no_other_svg_and_no_picture_that_is_too_large() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("red.png");
        std::fs::write(&path, file(image::ImageFormat::Png, (8, 8))).unwrap();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path fill="#f00" d="M0 0h8v8H0z"/></svg>"##;
        let large = file(image::ImageFormat::Png, (4097, 4096));
        for href in [path.to_str().unwrap(), &inside(svg), &inside(&large)] {
            assert_eq!(middle_of_an_svg_with(href), NOTHING);
        }
    }
}
