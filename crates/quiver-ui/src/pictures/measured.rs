use futures_util::FutureExt;
use gpui::{App, ImageSource, Resource, Task};
use quiver_theme::art::Picture;

use crate::pictures::decode::whole;
use crate::pictures::picture_file::PictureFile;

pub fn measured<T: Send + 'static>(
    source: impl Into<ImageSource>,
    measure: impl FnOnce(&Picture) -> T + Send + 'static,
    cx: &mut App,
) -> Task<Option<T>> {
    let ImageSource::Resource(source) = source.into() else {
        return Task::ready(None);
    };
    if is_failed(&source, cx) {
        cx.remove_asset::<PictureFile>(&source);
    }
    let (file, _) = cx.fetch_asset::<PictureFile>(&source);
    cx.background_executor().spawn(async move {
        let pixels = whole(&file.await?)?;
        let (width, height) = (pixels.width() as usize, pixels.height() as usize);
        Picture::new(width, height, pixels.as_raw()).map(|picture| measure(&picture))
    })
}

fn is_failed(
    source: &Resource,
    cx: &mut App,
) -> bool {
    let (file, _) = cx.fetch_asset::<PictureFile>(source);
    matches!(file.now_or_never(), Some(None))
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
        let path = std::env::temp_dir().join(format!("quiver-measured-{}.svg", std::process::id()));
        std::fs::write(&path, RED).unwrap();
        let found = cx.update(|cx| measured(path, seen, cx)).await;
        let red = Color::from_bytes([255, 0, 0]);
        assert_eq!(found, Some(((20, 10), Some(red))));
    }

    #[gpui::test]
    async fn a_picture_that_cannot_be_read_is_not_measured(cx: &mut TestAppContext) {
        let absent = std::env::temp_dir().join("quiver-measured-absent.png");
        let found = cx.update(|cx| measured(absent, seen, cx)).await;
        assert_eq!(found, None);
    }

    #[gpui::test]
    async fn a_picture_that_could_not_be_read_is_read_when_asked_again(cx: &mut TestAppContext) {
        let path = std::env::temp_dir().join(format!("quiver-late-{}.svg", std::process::id()));
        let early = cx.update(|cx| measured(path.clone(), seen, cx)).await;
        assert_eq!(early, None);
        std::fs::write(&path, RED).unwrap();
        let found = cx.update(|cx| measured(path, seen, cx)).await;
        let red = Color::from_bytes([255, 0, 0]);
        assert_eq!(found, Some(((20, 10), Some(red))));
    }
}
