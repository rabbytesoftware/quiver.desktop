use std::future::Future;
use std::sync::Arc;

use gpui::{App, Asset, DevicePixels, RenderImage, Resource, Size};
use image::{Frame, RgbaImage};

use crate::pictures::decoding::decode::covering;
use crate::pictures::picture_file::PictureFile;
use crate::pictures::rasters::drawn_raster::DrawnRaster;

#[derive(Debug)]
pub(crate) enum Raster {}

impl Asset for Raster {
    type Source = (Resource, Size<DevicePixels>);
    type Output = Option<DrawnRaster>;

    fn load(
        (source, frame): Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let (file, _) = cx.fetch_asset::<PictureFile>(&source);
        let frame = (u32::from(frame.width), u32::from(frame.height));
        async move {
            let bytes = file.await?;
            covering(&bytes, frame).map(|picture| DrawnRaster {
                image: in_the_card_s_order(picture),
                file_weight: bytes.len(),
            })
        }
    }
}

fn in_the_card_s_order(mut picture: RgbaImage) -> Arc<RenderImage> {
    picture.pixels_mut().for_each(|pixel| pixel.0.swap(0, 2));
    Arc::new(RenderImage::new([Frame::new(picture)]))
}
