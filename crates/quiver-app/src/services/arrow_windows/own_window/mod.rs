mod arrow_view;
mod deps;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use gpui::{AnyView, AnyWindowHandle, App, AppContext as _, Global, Window};

use crate::services::{Error, Result};
use crate::window::{close_window, open_arrow_window, ArrowWindowPlan};
use arrow_view::ArrowView;
pub use deps::OwnWindowsDeps;

pub struct OwnWindows {
    deps: OwnWindowsDeps,
    open: HashMap<String, AnyWindowHandle>,
}

impl Global for OwnWindows {}

impl OwnWindows {
    pub fn install(
        deps: OwnWindowsDeps,
        cx: &mut App,
    ) {
        cx.set_global(Self {
            deps,
            open: HashMap::new(),
        });
    }

    pub fn open(
        cx: &mut App,
        (arrow, title): (&str, &str),
        header: impl FnOnce(&mut Window, &mut App) -> AnyView,
    ) -> Result<()> {
        if Self::bring_forward(cx, arrow) {
            return Ok(());
        }
        let deps = cx.global::<Self>().deps.clone();
        let find_parent = (deps.expect_window)();
        let window = Self::open_window(cx, &deps, (arrow, title), header)?;
        cx.global_mut::<Self>()
            .open
            .insert(arrow.to_owned(), window);
        let parent = window
            .update(cx, |_, window, _| find_parent(window))
            .ok()
            .flatten();
        let shown = parent
            .ok_or_else(|| Error::Helper("the arrow's window has no handle".to_owned()))
            .and_then(|parent| deps.windows.open_in(arrow, title, parent));
        if shown.is_err() {
            Self::close(cx, arrow);
        }
        shown
    }

    fn open_window(
        cx: &mut App,
        deps: &OwnWindowsDeps,
        (arrow, title): (&str, &str),
        header: impl FnOnce(&mut Window, &mut App) -> AnyView,
    ) -> Result<AnyWindowHandle> {
        let plan = ArrowWindowPlan {
            arrow,
            title,
            store: deps.store.clone(),
            backing: deps.backing,
            pages: deps.pages.clone(),
        };
        let gone = (deps.clone(), arrow.to_owned());
        let shown = (deps.windows.clone(), arrow.to_owned());
        open_arrow_window(
            plan,
            cx,
            move |cx| Self::gone(&gone.0, &gone.1, cx),
            |window, cx| {
                let header = header(window, cx);
                cx.new(|cx| ArrowView::new(shown, header, window, cx))
            },
        )
        .map_err(|error| Error::Helper(error.to_string()))
    }

    pub fn bring_forward(
        cx: &mut App,
        arrow: &str,
    ) -> bool {
        let Some(window) = cx.global::<Self>().open.get(arrow).copied() else {
            return false;
        };
        window
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    }

    pub fn close(
        cx: &mut App,
        arrow: &str,
    ) {
        let Some(window) = cx.global_mut::<Self>().open.remove(arrow) else {
            return;
        };
        window
            .update(cx, |_, window, cx| close_window(window, cx))
            .ok();
    }

    pub fn close_all(cx: &mut App) {
        let Some(windows) = cx.try_global::<Self>() else {
            return;
        };
        let open: Vec<String> = windows.open.keys().cloned().collect();
        for arrow in open {
            Self::close(cx, &arrow);
        }
    }

    fn gone(
        deps: &OwnWindowsDeps,
        arrow: &str,
        cx: &mut App,
    ) {
        deps.windows.stop(arrow);
        (deps.wait_for_page_to_go)();
        let closed_by_person = cx.global_mut::<Self>().open.remove(arrow).is_some();
        if closed_by_person {
            (deps.stop_arrow)(arrow);
        }
    }
}
