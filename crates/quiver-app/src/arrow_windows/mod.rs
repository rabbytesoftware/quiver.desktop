mod arrow_view;
mod deps;
mod hosting;
mod own_window;
mod telling;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod unsaved_files;
mod window_header;

use std::collections::HashMap;

use gpui::{AnyView, AnyWindowHandle, App, AppContext as _, Global, Window};
use quiver_platform::window::ARROW_WINDOW;
use quiver_ui::ActiveQuiver as _;

use crate::services::{Error, PagesGone, WindowEvent};
use crate::window::{close_window, open_window, ClosedBy, WindowMemory, WindowPlan, ARROW_HEADER};
use arrow_view::ArrowView;
pub use deps::{FindParent, OwnWindowsDeps};
pub use hosting::{host_arrows, open_window_of};
use own_window::OwnWindow;
use unsaved_files::UnsavedFiles;

pub struct OwnWindows {
    deps: OwnWindowsDeps,
    open: HashMap<String, OwnWindow>,
}

impl Global for OwnWindows {}

impl OwnWindows {
    pub fn install(
        deps: OwnWindowsDeps,
        cx: &mut App,
    ) {
        let mut events = deps.windows.subscribe();
        cx.spawn(async move |cx| {
            while let Some(event) = events.recv().await {
                cx.update(|cx| Self::hear(event, cx)).ok();
            }
        })
        .detach();
        cx.set_global(Self {
            deps,
            open: HashMap::new(),
        });
    }

    pub fn open(
        cx: &mut App,
        host: &str,
        arrow: &str,
        title: &str,
        header: impl FnOnce(&mut Window, &mut App) -> AnyView,
        on_failure: impl FnOnce(&mut App) + 'static,
    ) {
        if Self::bring_forward(cx, arrow) {
            return;
        }
        let deps = cx.global::<Self>().deps.clone();
        let window = match open_for(&deps, arrow, title, header, cx) {
            Ok(window) => window,
            Err(error) => {
                log::error!("could not open a window for {arrow}: {error}");
                return on_failure(cx);
            }
        };
        let own = OwnWindow {
            window,
            unsaved: UnsavedFiles::default(),
            on_failure: Box::new(on_failure),
        };
        cx.global_mut::<Self>().open.insert(arrow.to_owned(), own);
        let parent = window
            .update(cx, |_, window, cx| (deps.find_parent)(window, cx))
            .ok()
            .flatten();
        let shown = parent
            .ok_or_else(|| Error::Page("the arrow's window has no handle".to_owned()))
            .and_then(|parent| deps.windows.open_in(host, arrow, title, parent));
        if let Err(error) = shown {
            log::error!("could not show {arrow} in its window: {error}");
            Self::failed(arrow, cx);
        }
    }

    pub fn bring_forward(
        cx: &mut App,
        arrow: &str,
    ) -> bool {
        let Some(window) = cx.global::<Self>().open.get(arrow).map(|own| own.window) else {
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
        if let Some(own) = Self::take(arrow, cx) {
            close_by(own.window, ClosedBy::Quiver, cx);
        }
    }

    pub fn reload(
        cx: &App,
        arrow: &str,
    ) {
        cx.global::<Self>().deps.windows.reload(arrow);
    }

    fn hear(
        event: WindowEvent,
        cx: &mut App,
    ) {
        match event {
            WindowEvent::Failed { namespace } => Self::failed(&namespace, cx),
            WindowEvent::Closed { namespace } => Self::closed_itself(&namespace, cx),
            WindowEvent::NotSaved { namespace, name } => {
                Self::not_saved(&namespace, name, cx);
            }
        }
    }

    fn failed(
        arrow: &str,
        cx: &mut App,
    ) {
        let Some(own) = Self::take(arrow, cx) else {
            return;
        };
        close_by(own.window, ClosedBy::Quiver, cx);
        (own.on_failure)(cx);
    }

    fn closed_itself(
        arrow: &str,
        cx: &mut App,
    ) {
        let open = &cx.global::<Self>().open;
        if let Some(window) = open.get(arrow).map(|own| own.window) {
            close_by(window, ClosedBy::Person, cx);
        }
    }

    fn leaves(
        deps: &OwnWindowsDeps,
        arrow: &str,
        by: ClosedBy,
        cx: &mut App,
    ) -> Option<PagesGone> {
        deps.windows.stop(arrow);
        let page_gone = (deps.page_gone)();
        Self::take(arrow, cx);
        if by == ClosedBy::Person {
            (deps.closed_by_person)(arrow, cx);
        }
        page_gone
    }
}

fn close_by(
    window: AnyWindowHandle,
    by: ClosedBy,
    cx: &mut App,
) {
    window
        .update(cx, |_, window, cx| close_window(window, by, cx))
        .ok();
}

fn open_for(
    deps: &OwnWindowsDeps,
    arrow: &str,
    title: &str,
    header: impl FnOnce(&mut Window, &mut App) -> AnyView,
    cx: &mut App,
) -> anyhow::Result<AnyWindowHandle> {
    let plan = WindowPlan {
        spec: &ARROW_WINDOW,
        title: title.to_owned(),
        header: ARROW_HEADER,
        memory: WindowMemory::of_arrow(deps.store.clone(), arrow),
        backing: cx.quiver().backing,
        pages: deps.pages.clone(),
        on_comeback: deps.on_comeback.clone(),
    };
    let (closing, closed) = (deps.clone(), arrow.to_owned());
    let (windows, shown, named) = (deps.windows.clone(), arrow.to_owned(), title.to_owned());
    open_window(
        plan,
        cx,
        move |by, cx| OwnWindows::leaves(&closing, &closed, by, cx),
        |window, cx| {
            let header = header(window, cx);
            cx.new(|cx| ArrowView::new(windows, shown, named, header, window, cx))
        },
    )
}
