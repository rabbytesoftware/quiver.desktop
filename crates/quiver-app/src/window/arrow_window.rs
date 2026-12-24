use std::sync::Arc;

use gpui::{AnyWindowHandle, App, Entity, Render, Window};
use quiver_platform::window::ARROW_WINDOW;
use quiver_state::persistence::KeyValueStore;
use quiver_ui::window_root;

use super::backing::Backing;
use super::open_windows::tend;
use super::window_care::{Kept, Upkeep};
use super::{options_of, ARROW_HEADER};
use crate::services::EmbeddedPages;

const KEY_PREFIX: &str = "quiver-window:";

pub struct ArrowWindowPlan<'a> {
    pub arrow: &'a str,
    pub title: &'a str,
    pub store: Arc<dyn KeyValueStore>,
    pub backing: Backing,
    pub pages: Option<Arc<EmbeddedPages>>,
}

pub fn open_arrow_window<V: Render>(
    plan: ArrowWindowPlan,
    cx: &mut App,
    on_close: impl Fn(&mut App) + 'static,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> anyhow::Result<AnyWindowHandle> {
    let kept = Kept {
        store: plan.store,
        key: format!("{KEY_PREFIX}{}", plan.arrow),
    };
    let mut options = options_of((&ARROW_WINDOW, ARROW_HEADER), &kept, plan.backing, cx);
    if let Some(titlebar) = &mut options.titlebar {
        titlebar.title = Some(plan.title.to_owned().into());
    }
    let upkeep = Upkeep {
        kept,
        backing: plan.backing,
        pages: plan.pages,
    };
    let window = cx.open_window(options, |window, cx| {
        let shown = build(window, cx);
        tend(window, cx, upkeep, move |_, cx| on_close(cx));
        window_root(shown, window, cx)
    })?;
    Ok(window.into())
}
