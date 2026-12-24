use std::time::Instant;

use crate::pictures::rasters::raster_state::RasterState;

pub(super) struct KeptRaster {
    pub state: RasterState,
    pub used: Instant,
}
