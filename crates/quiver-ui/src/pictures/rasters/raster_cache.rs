use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use gpui::{App, DevicePixels, Global, RenderImage, Resource, Size, Window};

use crate::pictures::picture_file::PictureFile;
use crate::pictures::rasters::kept_raster::KeptRaster;
use crate::pictures::rasters::raster::Raster;
use crate::pictures::rasters::raster_state::RasterState;

const ROOM: usize = 128 * 1024 * 1024;
const PIXEL: usize = 4;

type Key = (Resource, Size<DevicePixels>);

pub(crate) struct RasterCache {
    room: usize,
    kept: HashMap<Key, KeptRaster>,
    latest: HashMap<Resource, Arc<RenderImage>>,
}

impl Default for RasterCache {
    fn default() -> Self {
        Self {
            room: ROOM,
            kept: HashMap::new(),
            latest: HashMap::new(),
        }
    }
}

impl Global for RasterCache {}

impl RasterCache {
    pub(crate) fn holds(
        source: &Resource,
        cx: &mut App,
    ) -> bool {
        cx.default_global::<Self>().latest.contains_key(source)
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
        let earlier = cache.latest.get(source).cloned();
        match cache.meet(&key, now) {
            Some(RasterState::Drawn(image)) => return Some(image),
            Some(RasterState::Failed) => return earlier,
            None if earlier.is_some() => {
                draw_again(window, cx);
                return earlier;
            }
            _ => {}
        }
        let Some(image) = load(&key, window, cx) else {
            return earlier;
        };
        if earlier.is_none() {
            draw_again(window, cx);
            return None;
        }
        Some(image)
    }

    pub(crate) fn forget_failed(cx: &mut App) {
        let cache = cx.default_global::<Self>();
        let failed: Vec<_> = cache
            .kept
            .extract_if(|_, kept| kept.state == RasterState::Failed)
            .collect();
        for (key, _) in failed {
            cx.remove_asset::<Raster>(&key);
            cx.remove_asset::<PictureFile>(&key.0);
        }
    }

    fn meet(
        &mut self,
        key: &Key,
        now: Instant,
    ) -> Option<RasterState> {
        let Some(kept) = self.kept.get_mut(key) else {
            self.keep(key, RasterState::Met, now);
            return None;
        };
        kept.used = now;
        Some(kept.state.clone())
    }

    fn keep(
        &mut self,
        key: &Key,
        state: RasterState,
        used: Instant,
    ) {
        if let RasterState::Drawn(image) = &state {
            self.latest.insert(key.0.clone(), image.clone());
        }
        self.kept.insert(key.clone(), KeptRaster { state, used });
    }

    fn weight(&self) -> usize {
        let pixels = |frame: Size<DevicePixels>| frame.width.0 as usize * frame.height.0 as usize;
        self.kept
            .iter()
            .filter(|(_, kept)| kept.state.takes_room())
            .map(|((_, frame), _)| pixels(*frame) * PIXEL)
            .sum()
    }

    fn take_oldest(
        &mut self,
        spared: &Key,
    ) -> Vec<(Key, KeptRaster)> {
        let mut taken = Vec::new();
        while self.weight() > self.room {
            let others = self.kept.iter().filter(|(key, _)| *key != spared);
            let oldest = others.min_by_key(|(_, kept)| kept.used);
            let Some(key) = oldest.map(|(key, _)| key.clone()) else {
                break;
            };
            taken.extend(self.take(&key));
        }
        taken
    }

    fn take(
        &mut self,
        key: &Key,
    ) -> Option<(Key, KeptRaster)> {
        let taken = self.kept.remove_entry(key)?;
        self.latest
            .retain(|_, latest| taken.1.state != RasterState::Drawn(latest.clone()));
        Some(taken)
    }
}

fn load(
    key: &Key,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let now = cx.background_executor().now();
    cx.default_global::<RasterCache>()
        .keep(key, RasterState::Asked, now);
    make_room(key, window, cx);
    let image = window.use_asset::<Raster>(key, cx)?;
    let state = image
        .clone()
        .map_or(RasterState::Failed, RasterState::Drawn);
    cx.default_global::<RasterCache>().keep(key, state, now);
    image
}

fn make_room(
    spared: &Key,
    window: &mut Window,
    cx: &mut App,
) {
    for (key, kept) in cx.default_global::<RasterCache>().take_oldest(spared) {
        cx.remove_asset::<Raster>(&key);
        if let RasterState::Drawn(image) = kept.state {
            cx.drop_image(image, Some(window));
        }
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
    use std::time::Duration;

    use gpui::prelude::*;
    use gpui::{canvas, px, size, Context, Entity, TestAppContext, VisualTestContext};

    use super::*;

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

    fn drawing(name: &str) -> Resource {
        let folder = std::env::temp_dir().join(format!("quiver-raster-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("{name}.svg"));
        std::fs::write(&path, RED).unwrap();
        Resource::Path(Arc::from(path.as_path()))
    }

    fn square(side: i32) -> Size<DevicePixels> {
        size(DevicePixels(side), DevicePixels(side))
    }

    fn open<'a>(
        name: &str,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Host>, &'a mut VisualTestContext) {
        open_with(drawing(name), cx)
    }

    fn open_with(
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
        let (host, cx) = open("sizes", cx);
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
            let kept = cx.default_global::<RasterCache>().kept.keys();
            let mut sides: Vec<_> = kept.map(|(_, frame)| frame.width.0).collect();
            sides.sort_unstable();
            sides
        })
    }

    #[gpui::test]
    fn the_oldest_sizes_make_room_while_the_window_is_resized(cx: &mut TestAppContext) {
        let (host, cx) = open("room", cx);
        let room = (30 * 30 + 28 * 28) * PIXEL;
        cx.update(|_, cx| cx.default_global::<RasterCache>().room = room);
        for side in [26, 28, 30] {
            cx.executor().advance_clock(Duration::from_millis(1));
            resize(&host, side, cx);
        }
        assert_eq!(sides_kept(cx), [28, 30]);
        let weight = cx.update(|_, cx| cx.default_global::<RasterCache>().weight());
        assert_eq!(weight, room);
        let shown = host.read_with(cx, |host, _| host.shown.last().copied());
        assert_eq!(shown, Some(Some(30)));
    }

    #[gpui::test]
    fn a_picture_that_failed_is_asked_for_again_once_forgotten(cx: &mut TestAppContext) {
        let source = drawing("late");
        let Resource::Path(path) = &source else {
            panic!("a file: {source:?}");
        };
        std::fs::remove_file(path).unwrap();
        let (host, cx) = open_with(source.clone(), cx);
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
