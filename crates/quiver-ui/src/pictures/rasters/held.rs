use gpui::{DevicePixels, Resource, Size};

pub(super) type RasterKey = (Resource, Size<DevicePixels>);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Held {
    File(Resource),
    Raster(RasterKey),
}
