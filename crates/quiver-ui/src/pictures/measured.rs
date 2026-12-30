use gpui::{App, AppContext, ImageSource, Resource, Task};
use quiver_theme::art::Picture;

use crate::pictures::decoding::decode::whole;
use crate::pictures::picture_file::PictureFile;
use crate::pictures::rasters::raster_cache::RasterCache;

pub fn measured<T: Send + 'static>(
    source: impl Into<ImageSource>,
    measure: impl FnOnce(&Picture) -> T + Send + 'static,
    cx: &mut App,
) -> Task<Option<T>> {
    let ImageSource::Resource(source) = source.into() else {
        return Task::ready(None);
    };
    let (file, _) = cx.fetch_asset::<PictureFile>(&source);
    cx.spawn(async move |cx| {
        let bytes = file.await;
        let weight = bytes.as_ref().map(|bytes| bytes.len());
        cx.update(|cx| note(&source, weight, cx)).ok()?;
        cx.background_spawn(async move { read(&bytes?, measure) })
            .await
    })
}

fn note(
    source: &Resource,
    weight: Option<usize>,
    cx: &mut App,
) {
    let Some(weight) = weight else {
        return RasterCache::forget_file(source, cx);
    };
    RasterCache::keep_file(source, weight, cx);
}

fn read<T>(
    bytes: &[u8],
    measure: impl FnOnce(&Picture) -> T,
) -> Option<T> {
    let pixels = whole(bytes)?;
    let (width, height) = (pixels.width() as usize, pixels.height() as usize);
    Picture::new(width, height, pixels.as_raw()).map(|picture| measure(&picture))
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_theme::art::dominant_color;
    use quiver_theme::Color;

    use super::*;

    const RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 10"><path fill="#f00" d="M0 0h20v10H0z"/></svg>"##;

    fn seen(picture: &Picture) -> ((usize, usize), Option<Color>) {
        let size = (picture.width(), picture.height());
        (size, dominant_color(picture))
    }

    #[gpui::test]
    async fn a_picture_is_measured_at_its_own_size(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("red.svg");
        std::fs::write(&path, RED).unwrap();
        let found = cx.update(|cx| measured(path, seen, cx)).await;
        let red = Color::from_bytes([255, 0, 0]);
        assert_eq!(found, Some(((20, 10), Some(red))));
    }

    #[gpui::test]
    async fn a_picture_that_cannot_be_read_is_not_measured(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let absent = folder.path().join("absent.png");
        let found = cx.update(|cx| measured(absent, seen, cx)).await;
        assert_eq!(found, None);
    }

    #[gpui::test]
    async fn a_picture_that_could_not_be_read_is_read_when_asked_again(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("late.svg");
        let early = cx.update(|cx| measured(path.clone(), seen, cx)).await;
        assert_eq!(early, None);
        std::fs::write(&path, RED).unwrap();
        let found = cx.update(|cx| measured(path, seen, cx)).await;
        let red = Color::from_bytes([255, 0, 0]);
        assert_eq!(found, Some(((20, 10), Some(red))));
    }
}
