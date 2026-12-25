use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use gpui::{App, DevicePixels, Global, RenderImage, Resource, Size, Window};

use crate::pictures::picture_file::PictureFile;
use crate::pictures::rasters::held::{Held, RasterKey};
use crate::pictures::rasters::ledger::Ledger;
use crate::pictures::rasters::raster::Raster;
use crate::pictures::rasters::raster_state::RasterState;

#[derive(Default)]
pub(crate) struct RasterCache {
    ledger: Ledger<Held>,
    states: HashMap<RasterKey, RasterState>,
    latest: HashMap<Resource, Arc<RenderImage>>,
}

impl Global for RasterCache {}

impl RasterCache {
    pub(crate) fn holds(
        source: &Resource,
        cx: &mut App,
    ) -> bool {
        cx.default_global::<Self>().latest.contains_key(source)
    }

    pub(crate) fn has_failed(
        source: &Resource,
        cx: &mut App,
    ) -> bool {
        let mut states = cx.default_global::<Self>().states.iter();
        states.any(|((of, _), state)| of == source && matches!(state, RasterState::Failed))
    }

    pub(crate) fn latest(
        source: &Resource,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        cx.default_global::<Self>().latest.get(source).cloned()
    }

    pub(crate) fn picture(
        source: &Resource,
        frame: Size<DevicePixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let key = (source.clone(), frame);
        let now = cx.background_executor().now();
        let cache = cx.default_global::<Self>();
        cache.ledger.mark_used(&Held::Raster(key.clone()), now);
        let earlier = cache.latest.get(source).cloned();
        match cache.states.get(&key).cloned() {
            Some(RasterState::Drawn(image)) => return Some(image),
            Some(RasterState::Failed) => return earlier,
            None if earlier.is_some() => {
                cache.write(&key, RasterState::SizeSeen, now);
                make_room(&Held::Raster(key), Some(&mut *window), cx);
                draw_again(window, cx);
                return earlier;
            }
            _ => {}
        }
        let Some(image) = load(&key, window, cx) else {
            if Self::has_failed(source, cx) {
                draw_again(window, cx);
            }
            return earlier;
        };
        if earlier.is_none() {
            draw_again(window, cx);
            return None;
        }
        Some(image)
    }

    pub(crate) fn keep_file(
        source: &Resource,
        weight: usize,
        cx: &mut App,
    ) {
        let (file, now) = (Held::File(source.clone()), cx.background_executor().now());
        let ledger = &mut cx.default_global::<Self>().ledger;
        ledger.write(file.clone(), weight, now);
        make_room(&file, None, cx);
    }

    pub(crate) fn forget_file(
        source: &Resource,
        cx: &mut App,
    ) {
        forget(&Held::File(source.clone()), None, cx);
    }

    pub(crate) fn forget_failed(cx: &mut App) {
        let states = cx.default_global::<Self>().states.iter();
        let failed: Vec<_> = states
            .filter(|(_, state)| matches!(state, RasterState::Failed))
            .map(|(key, _)| Held::Raster(key.clone()))
            .collect();
        for raster in failed {
            forget(&raster, None, cx);
        }
    }

    fn write(
        &mut self,
        key: &RasterKey,
        state: RasterState,
        now: Instant,
    ) {
        if let RasterState::Drawn(image) = &state {
            self.latest.insert(key.0.clone(), image.clone());
        }
        let weight = state.weight_at(key.1);
        self.ledger.write(Held::Raster(key.clone()), weight, now);
        self.states.insert(key.clone(), state);
    }

    fn take(
        &mut self,
        key: &RasterKey,
    ) -> Option<Arc<RenderImage>> {
        let RasterState::Drawn(image) = self.states.remove(key)? else {
            return None;
        };
        let latest = self.latest.get(&key.0);
        if latest.is_some_and(|latest| Arc::ptr_eq(latest, &image)) {
            self.latest.remove(&key.0);
            let another = self.drawn_of(&key.0);
            self.latest
                .extend(another.map(|another| (key.0.clone(), another)));
        }
        Some(image)
    }

    fn drawn_of(
        &self,
        source: &Resource,
    ) -> Option<Arc<RenderImage>> {
        self.states.iter().find_map(|((of, _), state)| match state {
            RasterState::Drawn(image) if of == source => Some(image.clone()),
            _ => None,
        })
    }
}

fn load(
    key: &RasterKey,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let (raster, now) = (Held::Raster(key.clone()), cx.background_executor().now());
    cx.default_global::<RasterCache>()
        .write(key, RasterState::Asked, now);
    make_room(&raster, Some(&mut *window), cx);
    let Some(drawn) = window.use_asset::<Raster>(key, cx)? else {
        cx.default_global::<RasterCache>()
            .write(key, RasterState::Failed, now);
        RasterCache::forget_file(&key.0, cx);
        return None;
    };
    let cache = cx.default_global::<RasterCache>();
    let file = Held::File(key.0.clone());
    cache.ledger.write(file, drawn.file_weight, now);
    cache.write(key, RasterState::Drawn(drawn.image.clone()), now);
    make_room(&raster, Some(window), cx);
    Some(drawn.image)
}

fn make_room(
    spared: &Held,
    mut window: Option<&mut Window>,
    cx: &mut App,
) {
    while let Some(oldest) = cx.default_global::<RasterCache>().ledger.excess(spared) {
        forget(&oldest, window.as_deref_mut(), cx);
    }
}

fn forget(
    held: &Held,
    window: Option<&mut Window>,
    cx: &mut App,
) {
    let cache = cx.default_global::<RasterCache>();
    cache.ledger.strike(held);
    let key = match held {
        Held::File(source) => return cx.remove_asset::<PictureFile>(source),
        Held::Raster(key) => key,
    };
    let image = cache.take(key);
    cx.remove_asset::<Raster>(key);
    if let Some(image) = image {
        cx.drop_image(image, window);
    }
}

fn draw_again(
    window: &Window,
    cx: &mut App,
) {
    let view = window.current_view();
    cx.defer(move |cx| cx.notify(view));
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use gpui::prelude::*;
    use gpui::{canvas, px, size, Context, Entity, TestAppContext, VisualTestContext};
    use tempfile::TempDir;

    use super::*;
    use crate::pictures::rasters::raster_state::PIXEL;

    const RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"><path fill="#f00" d="M0 0h1v1H0z"/></svg>"##;

    struct Host {
        source: Resource,
        side: i32,
        shown: Vec<Option<i32>>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let (source, frame) = (self.source.clone(), square(self.side));
            let host = cx.entity();
            let draw = move |_, window: &mut Window, cx: &mut App| {
                let picture = RasterCache::picture(&source, frame, window, cx);
                let side = picture.map(|picture| picture.size(0).width.0);
                host.update(cx, |host, _| host.shown.push(side));
            };
            canvas(draw, |_, (), _, _| ()).size(px(10.0))
        }
    }

    fn drawing(folder: &TempDir) -> Resource {
        let path = folder.path().join("red.svg");
        std::fs::write(&path, RED).unwrap();
        Resource::Path(Arc::from(path.as_path()))
    }

    fn square(side: i32) -> Size<DevicePixels> {
        size(DevicePixels(side), DevicePixels(side))
    }

    fn open(
        source: Resource,
        cx: &mut TestAppContext,
    ) -> (Entity<Host>, &mut VisualTestContext) {
        let host = Host {
            source,
            side: 14,
            shown: Vec::new(),
        };
        let (host, cx) = cx.add_window_view(|_, _| host);
        settle(cx);
        (host, cx)
    }

    fn settle(cx: &mut VisualTestContext) {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update(|window, _| window.refresh());
        }
        cx.run_until_parked();
    }

    #[gpui::test]
    fn the_last_size_shows_until_the_new_one_is_drawn(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let (host, cx) = open(drawing(&folder), cx);
        let shown = host.update(cx, |host, _| std::mem::take(&mut host.shown));
        assert_eq!(shown.first(), Some(&None), "nothing is read while drawing");
        assert_eq!(shown.last(), Some(&Some(14)));
        resize(&host, 28, cx);
        let shown = host.update(cx, |host, _| std::mem::take(&mut host.shown));
        assert_eq!(shown.first(), Some(&Some(14)), "a size just met");
        assert_eq!(shown.last(), Some(&Some(28)));
        assert!(!shown.contains(&None), "it never disappears: {shown:?}");
    }

    fn resize(
        host: &Entity<Host>,
        side: i32,
        cx: &mut VisualTestContext,
    ) {
        host.update(cx, |host, cx| {
            host.side = side;
            cx.notify();
        });
        settle(cx);
    }

    fn sides_kept(cx: &mut VisualTestContext) -> Vec<i32> {
        cx.update(|_, cx| {
            let states = cx.default_global::<RasterCache>().states.keys();
            let mut sides: Vec<_> = states.map(|(_, frame)| frame.width.0).collect();
            sides.sort_unstable();
            sides
        })
    }

    #[gpui::test]
    fn the_latest_picture_is_given_without_asking_for_another(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let source = drawing(&folder);
        let unknown = Resource::Path(Arc::from(Path::new("unknown")));
        let (_, cx) = open(source.clone(), cx);
        let side = |source: &Resource, cx: &mut VisualTestContext| {
            let latest = cx.update(|_, cx| RasterCache::latest(source, cx));
            latest.map(|picture| picture.size(0).width.0)
        };
        assert_eq!(side(&source, cx), Some(14));
        assert_eq!(side(&unknown, cx), None);
        assert_eq!(sides_kept(cx), [14]);
    }

    #[gpui::test]
    fn the_oldest_sizes_make_room_while_the_window_is_resized(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let (host, cx) = open(drawing(&folder), cx);
        let room = (30 * 30 + 28 * 28) * PIXEL + RED.len();
        cx.update(|_, cx| cx.default_global::<RasterCache>().ledger.room = room);
        for side in [26, 28, 30] {
            cx.executor().advance_clock(Duration::from_millis(1));
            resize(&host, side, cx);
        }
        assert_eq!(sides_kept(cx), [28, 30]);
        let weight = cx.update(|_, cx| cx.default_global::<RasterCache>().ledger.weight());
        assert_eq!(weight, room);
        let shown = host.read_with(cx, |host, _| host.shown.last().copied());
        assert_eq!(shown, Some(Some(30)));
    }

    #[gpui::test]
    fn a_picture_is_held_as_long_as_one_of_its_sizes_is(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let source = drawing(&folder);
        let (host, cx) = open(source.clone(), cx);
        resize(&host, 28, cx);
        let raster = |side| Held::Raster((source.clone(), square(side)));
        let held = [28, 14].map(|side| {
            cx.update(|_, cx| {
                forget(&raster(side), None, cx);
                RasterCache::holds(&source, cx)
            })
        });
        assert_eq!(held, [true, false]);
    }

    #[gpui::test]
    fn the_bytes_of_the_oldest_file_make_room_too(cx: &mut TestAppContext) {
        let [first, second] =
            ["first", "second"].map(|name| Resource::Path(Arc::from(Path::new(name))));
        cx.update(|cx| {
            cx.default_global::<RasterCache>().ledger.room = 10;
            RasterCache::keep_file(&first, 6, cx);
        });
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.update(|cx| RasterCache::keep_file(&second, 7, cx));
        let weight = cx.update(|cx| cx.default_global::<RasterCache>().ledger.weight());
        assert_eq!(weight, 7);
    }

    #[gpui::test]
    fn a_picture_that_failed_is_asked_for_again_once_forgotten(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let source = drawing(&folder);
        let Resource::Path(path) = &source else {
            panic!("a file: {source:?}");
        };
        std::fs::remove_file(path).unwrap();
        let (host, cx) = open(source.clone(), cx);
        std::fs::write(path, RED).unwrap();
        settle(cx);
        let shown = host.read_with(cx, |host, _| host.shown.last().copied());
        assert_eq!(shown, Some(None), "not asked for on every frame");
        cx.update(|_, cx| RasterCache::forget_failed(cx));
        settle(cx);
        let shown = host.read_with(cx, |host, _| host.shown.last().copied());
        assert_eq!(shown, Some(Some(14)));
    }
}
