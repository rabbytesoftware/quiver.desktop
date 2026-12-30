use std::iter;
use std::sync::Arc;

use gpui::{point, px, size, Bounds, Corners, Pixels, Point, RenderImage, Window};
use image::{Frame, RgbaImage};
use quiver_theme::gradient::{TextureKind, Tile};

const BLOCK: u32 = 3;
const PIXEL: usize = 4;

type Key = (TextureKind, f32);

#[derive(Default)]
pub(super) struct Grain {
    block: Option<(Key, Arc<RenderImage>)>,
}

impl Grain {
    pub(super) fn paint(
        &mut self,
        kind: TextureKind,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let scale = window.scale_factor();
        let Some(block) = self.block((kind, scale)) else {
            return;
        };
        let side = px(block.size(0).width.0 as f32 / scale);
        for corner in corners(bounds, side) {
            let tile = Bounds::new(corner, size(side, side));
            let painted = window.paint_image(tile, Corners::default(), block.clone(), 0, false);
            if let Err(error) = painted {
                log::warn!("the window's texture could not be painted: {error}");
            }
        }
    }

    fn block(
        &mut self,
        key: Key,
    ) -> Option<Arc<RenderImage>> {
        let kept = self.block.as_ref().filter(|(kept, _)| *kept == key);
        if let Some((_, block)) = kept {
            return Some(block.clone());
        }
        let block = decoded(key)?;
        self.block = Some((key, block.clone()));
        Some(block)
    }
}

fn corners(
    bounds: Bounds<Pixels>,
    side: Pixels,
) -> impl Iterator<Item = Point<Pixels>> {
    let steps = move |from: Pixels, to: Pixels| {
        iter::successors(Some(from), move |at| Some(*at + side)).take_while(move |at| *at < to)
    };
    steps(bounds.top(), bounds.bottom())
        .flat_map(move |y| steps(bounds.left(), bounds.right()).map(move |x| point(x, y)))
}

fn decoded((kind, scale): Key) -> Option<Arc<RenderImage>> {
    let tile = kind
        .tile(scale)
        .inspect_err(|error| log::warn!("a texture could not be decoded: {error}"))
        .ok()??;
    let (width, height) = (tile.width() * BLOCK, tile.height() * BLOCK);
    let pixels = RgbaImage::from_raw(width, height, repeated(&tile))?;
    Some(Arc::new(RenderImage::new([Frame::new(pixels)])))
}

fn repeated(tile: &Tile) -> Vec<u8> {
    let row = tile.width() as usize * PIXEL;
    let widened: Vec<u8> = tile
        .bgra()
        .chunks_exact(row)
        .flat_map(|row| row.repeat(BLOCK as usize))
        .collect();
    widened.repeat(BLOCK as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_is_painted_in_blocks_of_nine() {
        let tile = TextureKind::Sand.tile(1.0).unwrap().unwrap();
        let block = decoded((TextureKind::Sand, 1.0)).unwrap();
        assert_eq!(block.size(0).map(|side| side.0), size(300, 300));
        let bytes = block.as_bytes(0).unwrap();
        let at = |x: usize, y: usize| &bytes[(y * 300 + x) * PIXEL..][..PIXEL];
        for (x, y) in [(0, 0), (7, 3), (99, 99)] {
            let source = &tile.bgra()[(y * 100 + x) * PIXEL..][..PIXEL];
            assert_eq!(at(x, y), source, "{x} {y}");
            assert_eq!(at(x + 200, y + 100), source, "repeated {x} {y}");
        }
    }

    #[test]
    fn a_texture_is_decoded_once() {
        let mut grain = Grain::default();
        let [first, again] = [2.0, 2.0].map(|scale| grain.block((TextureKind::Grain, scale)));
        assert!(Arc::ptr_eq(&first.unwrap(), &again.unwrap()));
    }

    #[test]
    fn the_blocks_cover_the_window_from_its_corner() {
        let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(250.0), px(100.0)));
        let placed: Vec<_> = corners(bounds, px(100.0)).collect();
        assert_eq!(placed, [0.0, 100.0, 200.0].map(|x| point(px(x), px(0.0))));
    }
}
