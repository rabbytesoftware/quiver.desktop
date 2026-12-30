use image::imageops::{crop_imm, resize, FilterType};
use image::{Rgba, RgbaImage};

const OPAQUE: u32 = 255;
const HALF: u32 = OPAQUE / 2;

pub fn scaled_to_cover(
    source: &RgbaImage,
    frame: (u32, u32),
) -> RgbaImage {
    let (left, top, width, height) = covering_part(source.dimensions(), frame);
    let mut part = crop_imm(source, left, top, width, height).to_image();
    if frame.0 >= width || frame.1 >= height {
        return part;
    }
    part.pixels_mut().for_each(premultiply);
    let mut small = resize(&part, frame.0, frame.1, FilterType::Lanczos3);
    small.pixels_mut().for_each(unpremultiply);
    small
}

fn covering_part(
    (width, height): (u32, u32),
    (frame_width, frame_height): (u32, u32),
) -> (u32, u32, u32, u32) {
    if frame_width == 0 || frame_height == 0 {
        return (0, 0, width, height);
    }
    let kept_width = share(height, frame_width, frame_height).min(width);
    let kept_height = share(width, frame_height, frame_width).min(height);
    let (left, top) = ((width - kept_width) / 2, (height - kept_height) / 2);
    (left, top, kept_width, kept_height)
}

fn share(
    side: u32,
    part: u32,
    whole: u32,
) -> u32 {
    let share = (u64::from(side) * u64::from(part)).div_ceil(u64::from(whole));
    u32::try_from(share).unwrap_or(u32::MAX)
}

fn premultiply(pixel: &mut Rgba<u8>) {
    let [first, second, third, alpha] = &mut pixel.0;
    let cover = u32::from(*alpha);
    for channel in [first, second, third] {
        let scaled = (u32::from(*channel) * cover + HALF) / OPAQUE;
        *channel = u8::try_from(scaled).unwrap_or(u8::MAX);
    }
}

fn unpremultiply(pixel: &mut Rgba<u8>) {
    let [first, second, third, alpha] = &mut pixel.0;
    let cover = u32::from(*alpha);
    for channel in [first, second, third] {
        let scaled = (u32::from(*channel) * OPAQUE + cover / 2).checked_div(cover);
        *channel = u8::try_from(scaled.unwrap_or(0)).unwrap_or(u8::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_picture_loses_its_sides_and_a_tall_one_its_top_and_bottom() {
        let cases = [
            ((1600, 630), (440, 220), (170, 0, 1260, 630)),
            ((600, 1200), (440, 220), (0, 450, 600, 300)),
            ((880, 440), (440, 220), (0, 0, 880, 440)),
        ];
        for (source, frame, part) in cases {
            assert_eq!(covering_part(source, frame), part, "{source:?}");
        }
    }

    #[test]
    fn a_picture_takes_the_pixels_of_its_frame_and_is_never_enlarged() {
        let cases = [
            ((64, 64), (16, 16), (16, 16)),
            ((64, 32), (16, 16), (16, 16)),
            ((8, 8), (16, 16), (8, 8)),
            ((8, 400), (16, 16), (8, 8)),
        ];
        for ((width, height), frame, expected) in cases {
            let source = RgbaImage::from_pixel(width, height, Rgba([10, 200, 30, 255]));
            let drawn = scaled_to_cover(&source, frame);
            assert_eq!(drawn.dimensions(), expected, "{width}x{height}");
            assert_eq!(drawn.get_pixel(0, 0), &Rgba([10, 200, 30, 255]));
        }
    }

    #[test]
    fn the_colour_of_transparent_pixels_does_not_bleed_into_the_edges() {
        let source = RgbaImage::from_fn(64, 64, |x, _| {
            let alpha = if x < 30 { u8::MAX } else { 0 };
            Rgba([u8::MAX, alpha, alpha, alpha])
        });
        let drawn = scaled_to_cover(&source, (16, 16));
        let visible: Vec<_> = drawn.pixels().filter(|pixel| pixel.0[3] > 16).collect();
        assert!(visible.iter().any(|pixel| pixel.0[3] < 255), "a soft edge");
        for pixel in visible {
            assert!(
                pixel.0[..3].iter().all(|channel| *channel > 240),
                "{pixel:?}"
            );
        }
    }
}
