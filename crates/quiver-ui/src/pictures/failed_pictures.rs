use gpui::App;

use crate::pictures::rasters::raster_cache::RasterCache;

pub fn forget_failed_pictures(cx: &mut App) {
    RasterCache::forget_failed(cx);
}
