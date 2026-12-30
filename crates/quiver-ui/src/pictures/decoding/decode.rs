use std::io::Cursor;

use image::{DynamicImage, ImageReader, ImageResult, Limits, RgbaImage};
use quiver_theme::art::scaled_to_cover;

use crate::pictures::decoding::drawing::Drawing;

const ROOM: u64 = 128 * 1024 * 1024;

pub(crate) fn whole(bytes: &[u8]) -> Option<RgbaImage> {
    if is_photo(bytes) {
        return decoded(bytes);
    }
    Drawing::read(bytes)?.at_its_own_size()
}

pub(crate) fn covering(
    bytes: &[u8],
    frame: (u32, u32),
) -> Option<RgbaImage> {
    let source = match is_photo(bytes) {
        true => decoded(bytes)?,
        false => Drawing::read(bytes)?.over(frame)?,
    };
    Some(scaled_to_cover(&source, frame))
}

fn is_photo(bytes: &[u8]) -> bool {
    image::guess_format(bytes).is_ok()
}

fn decoded(bytes: &[u8]) -> Option<RgbaImage> {
    decoded_within(bytes, ROOM)
        .inspect_err(|error| log::warn!("a picture was not decoded: {error}"))
        .ok()
}

fn decoded_within(
    bytes: &[u8],
    room: u64,
) -> ImageResult<RgbaImage> {
    let mut limits = Limits::default();
    limits.max_alloc = Some(room);
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    reader.limits(limits);
    reader.decode().map(DynamicImage::into_rgba8)
}

#[cfg(test)]
mod tests {
    use image::codecs::gif::GifEncoder;
    use image::{Frame, ImageError, ImageFormat, Rgba};

    use super::*;

    const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
    const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
    const FRAME: (u32, u32) = (14, 14);

    fn png(picture: &RgbaImage) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn two_frame_gif() -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = GifEncoder::new(&mut bytes);
        for ink in [RED, BLUE] {
            let frame = Frame::new(RgbaImage::from_pixel(64, 64, ink));
            encoder.encode_frame(frame).unwrap();
        }
        drop(encoder);
        bytes
    }

    #[test]
    fn a_drawing_of_any_shape_fills_the_pixels_of_its_frame() {
        for (width, height) in [(24, 24), (100, 50), (50, 100)] {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}"><path fill="#f00" d="M0 0h{width}v{height}H0z"/></svg>"##
            );
            let picture = covering(svg.as_bytes(), FRAME).unwrap();
            assert_eq!(
                picture,
                RgbaImage::from_pixel(14, 14, RED),
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn an_animated_picture_shows_its_first_frame() {
        let picture = covering(&two_frame_gif(), FRAME).unwrap();
        assert_eq!(picture, RgbaImage::from_pixel(14, 14, RED));
    }

    #[test]
    fn bytes_that_are_no_picture_give_none() {
        let truncated = png(&RgbaImage::new(64, 64))[..20].to_vec();
        for bytes in [b"not a picture".to_vec(), truncated, Vec::new()] {
            assert_eq!(covering(&bytes, FRAME), None);
        }
    }

    #[test]
    fn a_picture_that_needs_more_room_than_it_may_have_is_refused() {
        let source = RgbaImage::from_pixel(64, 32, BLUE);
        let needed = 64 * 32 * 4;
        let within = |room| decoded_within(&png(&source), room);
        assert_eq!(within(needed).unwrap(), source);
        let refused = within(needed - 1);
        assert!(matches!(refused, Err(ImageError::Limits(_))), "{refused:?}");
    }

    #[test]
    fn a_whole_picture_keeps_its_own_size() {
        let source = RgbaImage::from_pixel(64, 32, BLUE);
        assert_eq!(whole(&png(&source)), Some(source));
    }
}
