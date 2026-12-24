use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, DevicePixels, Global, RenderImage, Resource, Size, Window};

use crate::pictures::raster::Raster;

const ROOM: usize = 128 * 1024 * 1024;
const PIXEL: usize = 4;
const IDLE_BEFORE_RELEASE: Duration = Duration::from_secs(10);

type Key = (Resource, Size<DevicePixels>);

struct Kept {
    image: Arc<RenderImage>,
    used: Instant,
}

#[derive(Default)]
pub(crate) struct RasterCache {
    asked: HashSet<Key>,
    kept: HashMap<Key, Kept>,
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

    pub(crate) fn picture(
        source: &Resource,
        frame: Size<DevicePixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let key = (source.clone(), frame);
        let now = cx.background_executor().now();
        let cache = cx.default_global::<Self>();
        if let Some(kept) = cache.kept.get_mut(&key) {
            kept.used = now;
            return Some(kept.image.clone());
        }
        let earlier = cache.latest.get(source).cloned();
        let is_new_size = cache.asked.insert(key.clone());
        if earlier.is_some() && is_new_size {
            draw_again(window, cx);
            return earlier;
        }
        let Some(image) = window.use_asset::<Raster>(&key, cx).flatten() else {
            return earlier;
        };
        make_room(now, window, cx);
        let cache = cx.default_global::<Self>();
        cache.latest.insert(key.0.clone(), image.clone());
        let kept = Kept {
            image: image.clone(),
            used: now,
        };
        cache.kept.insert(key, kept);
        if earlier.is_none() {
            draw_again(window, cx);
            return None;
        }
        Some(image)
    }

    fn weight(&self) -> usize {
        let pixels = |(_, frame): &Key| frame.width.0 as usize * frame.height.0 as usize;
        self.kept.keys().map(pixels).sum::<usize>() * PIXEL
    }

    fn take_idle(
        &mut self,
        now: Instant,
    ) -> Vec<(Key, Arc<RenderImage>)> {
        let is_idle = |kept: &Kept| now.duration_since(kept.used) >= IDLE_BEFORE_RELEASE;
        let idle: Vec<_> = self.kept.extract_if(|_, kept| is_idle(kept)).collect();
        for (key, kept) in &idle {
            self.asked.remove(key);
            if self.latest.get(&key.0) == Some(&kept.image) {
                self.latest.remove(&key.0);
            }
        }
        idle.into_iter()
            .map(|(key, kept)| (key, kept.image))
            .collect()
    }
}

fn draw_again(
    window: &Window,
    cx: &mut App,
) {
    let view = window.current_view();
    cx.defer(move |cx| cx.notify(view));
}

fn make_room(
    now: Instant,
    window: &mut Window,
    cx: &mut App,
) {
    let cache = cx.default_global::<RasterCache>();
    if cache.weight() < ROOM {
        return;
    }
    for (key, image) in cache.take_idle(now) {
        cx.remove_asset::<Raster>(&key);
        cx.drop_image(image, Some(window));
    }
}

#[cfg(test)]
mod tests {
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
        let host = Host {
            source: drawing(name),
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
        host.update(cx, |host, cx| {
            host.side = 28;
            cx.notify();
        });
        settle(cx);
        let shown = host.update(cx, |host, _| std::mem::take(&mut host.shown));
        assert_eq!(shown.first(), Some(&Some(14)), "a size just met");
        assert_eq!(shown.last(), Some(&Some(28)));
        assert!(!shown.contains(&None), "it never disappears: {shown:?}");
    }

    #[gpui::test]
    fn only_the_idle_sizes_make_room(cx: &mut TestAppContext) {
        let (host, cx) = open("idle", cx);
        let source = host.read_with(cx, |host, _| host.source.clone());
        let now = cx.executor().now();
        cx.update(|_, cx| {
            assert!(RasterCache::holds(&source, cx));
            let cache = cx.default_global::<RasterCache>();
            assert!(cache.take_idle(now).is_empty(), "still in use");
            assert_eq!(cache.take_idle(now + IDLE_BEFORE_RELEASE).len(), 1);
            assert!(!RasterCache::holds(&source, cx));
        });
    }
}
