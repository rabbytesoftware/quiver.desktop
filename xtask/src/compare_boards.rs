use anyhow::{bail, Context, Result};
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

use crate::args::Args;

type Pixel = [u8; CHANNELS];

const CHANNELS: usize = 4;
const OPAQUE: u8 = 255;
const OUTSIDE: Pixel = [255, 0, 255, OPAQUE];
const DIFFERENT: Pixel = [220, 38, 38, OPAQUE];
const BETWEEN: u8 = 128;
const GAP: usize = 8;
const THRESHOLD: u8 = 24;
const PERCENT: f64 = 100.0;

pub struct Rgba {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

fn decode(path: &Path) -> Result<Rgba> {
    let mut decoder =
        png::Decoder::new(File::open(path).with_context(|| path.display().to_string())?);
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf)?;
    buf.truncate(info.buffer_size());
    let data = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => {
            let (pixels, _) = buf.as_chunks();
            pixels
                .iter()
                .flat_map(|&[r, g, b]| [r, g, b, OPAQUE])
                .collect()
        }
        png::ColorType::GrayscaleAlpha => {
            let (pixels, _) = buf.as_chunks();
            pixels.iter().flat_map(|&[g, a]| [g, g, g, a]).collect()
        }
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, OPAQUE]).collect(),
        png::ColorType::Indexed => bail!("{}: indexed PNG was not expanded", path.display()),
    };
    Ok(Rgba {
        width: info.width as usize,
        height: info.height as usize,
        data,
    })
}

fn encode(
    path: &Path,
    img: &Rgba,
) -> Result<()> {
    let mut enc = png::Encoder::new(
        BufWriter::new(File::create(path)?),
        img.width as u32,
        img.height as u32,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(&img.data)?;
    Ok(())
}

fn pixel(
    img: &Rgba,
    x: usize,
    y: usize,
) -> Pixel {
    if x >= img.width || y >= img.height {
        return OUTSIDE;
    }
    let i = (y * img.width + x) * CHANNELS;
    [img.data[i], img.data[i + 1], img.data[i + 2], OPAQUE]
}

fn differs(
    a: Pixel,
    b: Pixel,
    threshold: u8,
) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > threshold)
}

fn faded(pixel: Pixel) -> Pixel {
    let [red, green, blue, _] = pixel.map(|channel| channel / 4 + 190);
    [red, green, blue, OPAQUE]
}

pub fn difference_ratio(
    a: &Rgba,
    b: &Rgba,
    threshold: u8,
) -> f64 {
    let (w, h) = (a.width.max(b.width), a.height.max(b.height));
    let total = (w * h).max(1);
    let bad = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| differs(pixel(a, x, y), pixel(b, x, y), threshold))
        .count();
    bad as f64 / total as f64
}

fn side_by_side(
    a: &Rgba,
    b: &Rgba,
    threshold: u8,
) -> Rgba {
    let (w, h) = (a.width.max(b.width), a.height.max(b.height));
    let (second, third) = (w + GAP, 2 * (w + GAP));
    let width = third + w;
    let mut data = vec![BETWEEN; width * h * CHANNELS];
    let mut put = |x: usize, y: usize, pixel: Pixel| {
        let i = (y * width + x) * CHANNELS;
        data[i..i + CHANNELS].copy_from_slice(&pixel);
    };
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let (left, right) = (pixel(a, x, y), pixel(b, x, y));
        let difference = match differs(left, right, threshold) {
            true => DIFFERENT,
            false => faded(left),
        };
        put(x, y, left);
        put(second + x, y, right);
        put(third + x, y, difference);
    }
    Rgba {
        width,
        height: h,
        data,
    }
}

pub fn run(raw: Vec<String>) -> Result<()> {
    let args = Args::parse(raw, &["shots", "boards", "out", "threshold"])?;
    let shots = Path::new(args.flag("shots").context("--shots <dir> is required")?);
    let boards = Path::new(args.flag("boards").context("--boards <dir> is required")?);
    let out = Path::new(args.flag("out").unwrap_or("docker/native/evidence/compare"));
    let threshold: u8 = args
        .flag("threshold")
        .map(str::parse)
        .transpose()?
        .unwrap_or(THRESHOLD);
    fs::create_dir_all(out)?;
    let mut names: Vec<_> = fs::read_dir(boards)?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".png"))
        .collect();
    names.sort();
    let mut summary = String::from("screen\tdiffering_pixels\n");
    for name in names {
        let shot = shots.join(&name);
        if !shot.exists() {
            println!("{name}: no app screenshot, skipped");
            continue;
        }
        let (app, board) = (decode(&shot)?, decode(&boards.join(&name))?);
        let ratio = difference_ratio(&app, &board, threshold);
        encode(&out.join(&name), &side_by_side(&app, &board, threshold))?;
        println!("{name}: {:.2}% differ", ratio * PERCENT);
        summary.push_str(&format!("{name}\t{:.4}\n", ratio * PERCENT));
    }
    fs::write(out.join("summary.tsv"), summary)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(
        w: usize,
        h: usize,
        v: u8,
    ) -> Rgba {
        Rgba {
            width: w,
            height: h,
            data: vec![v; w * h * 4],
        }
    }

    #[test]
    fn identical_images_do_not_differ() {
        assert_eq!(difference_ratio(&flat(4, 4, 10), &flat(4, 4, 10), 24), 0.0);
    }

    #[test]
    fn small_deltas_stay_below_the_threshold() {
        assert_eq!(difference_ratio(&flat(2, 2, 10), &flat(2, 2, 30), 24), 0.0);
        assert_eq!(difference_ratio(&flat(2, 2, 10), &flat(2, 2, 200), 24), 1.0);
    }

    #[test]
    fn the_missing_area_counts_as_different() {
        assert_eq!(difference_ratio(&flat(2, 1, 10), &flat(1, 1, 10), 24), 0.5);
    }
}
