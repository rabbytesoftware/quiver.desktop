use std::sync::Arc;

use gpui::RenderImage;
use image::imageops::crop_imm;
use image::{Frame, RgbaImage};
use quiver_theme::gradient::{TextureKind, Tile};

use crate::theme_picker::raster::device_side;
use crate::theme_picker::texture_dial::knob_dial::DISC;

type Shown = (TextureKind, f32);
type Key = (TextureKind, u16, u32);
type Face = (Key, Option<Arc<RenderImage>>);

#[derive(Debug, Default)]
pub(super) struct FaceCache {
    faces: Vec<Face>,
}

impl FaceCache {
    pub(super) fn face(
        &mut self,
        (kind, knob): Shown,
        scale: f32,
    ) -> Option<Arc<RenderImage>> {
        let side = device_side(knob * DISC, scale);
        let key = (kind, side, scale.to_bits());
        if let Some((_, face)) = self.faces.iter().find(|(kept, _)| *kept == key) {
            return face.clone();
        }
        let face = decode(kind, side, scale);
        self.faces.push((key, face.clone()));
        face
    }

    pub(super) fn drawn(&self) -> impl Iterator<Item = Arc<RenderImage>> {
        let faces = self.faces.iter().filter_map(|(_, face)| face.clone());
        faces.collect::<Vec<_>>().into_iter()
    }
}

fn decode(
    kind: TextureKind,
    side: u16,
    scale: f32,
) -> Option<Arc<RenderImage>> {
    match kind.tile(scale) {
        Ok(tile) => tile.and_then(|tile| disc_of(&tile, side.into())),
        Err(error) => {
            log::warn!("a texture tile could not be decoded: {error}");
            None
        }
    }
}

fn disc_of(
    tile: &Tile,
    side: u32,
) -> Option<Arc<RenderImage>> {
    let whole = RgbaImage::from_raw(tile.width(), tile.height(), tile.bgra().to_vec())?;
    let corner = crop_imm(&whole, 0, 0, side, side).to_image();
    Some(Arc::new(RenderImage::new([Frame::new(corner)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_is_decoded_once_per_kind_and_scale() {
        let mut cache = FaceCache::default();
        let first = cache.face((TextureKind::Sand, 65.0), 2.0).expect("sand");
        assert_eq!(
            cache.face((TextureKind::Sand, 65.0), 2.0),
            Some(Arc::clone(&first))
        );
        let other = cache.face((TextureKind::Sand, 65.0), 1.0).expect("sand");
        assert_ne!(first.size(0), other.size(0), "per scale");
        assert_eq!(cache.face((TextureKind::None, 65.0), 2.0), None, "no tile");
        assert_eq!(cache.drawn().count(), 2, "kept");
    }
}
