mod arrow_window;
mod backing;
mod blur;
mod memory;
mod mode;
mod open_windows;
mod page_look;
mod presenting;
mod quitting;
#[cfg(test)]
mod tests;
mod window_buttons;
mod window_care;

use std::sync::Arc;

use gpui::{
    px, size, AnyWindowHandle, App, AppContext as _, TitlebarOptions, Window, WindowOptions,
};
use quiver_platform::placement::Sizes;
use quiver_platform::window::{WindowSpec, MAIN_WINDOW};
use quiver_ui::{install, window_root, QuiverTheme};

pub use arrow_window::{open_arrow_window, ArrowWindowPlan};
pub use backing::{system_backing, Backing};
pub use mode::{tone, tone_of};
pub use open_windows::close_window;
pub use presenting::prepare;
pub use quitting::quit_soon;
pub use window_buttons::{centred_in, follow_header, ARROW_HEADER, MAIN_HEADER};

use crate::model::app_model;
use crate::services::{termination, AppServices, OwnWindows, OwnWindowsDeps};
use crate::shell::AppShell;
use window_care::{Kept, Upkeep};

const MAIN_WINDOW_KEY: &str = "quiver-window";

pub fn open_main_window(
    cx: &mut App,
    system: Backing,
) -> Option<AnyWindowHandle> {
    let backing = backing::backing_under(presenting::presenting(), system);
    let app = app_model(cx);
    install(
        cx,
        mode::mode_of(app.read(cx).theme, cx.window_appearance()),
    );
    let services = app.read(cx).services.clone();
    let kept = Kept {
        store: services.key_value.clone(),
        key: MAIN_WINDOW_KEY.to_owned(),
    };
    let options = options_of((&MAIN_WINDOW, MAIN_HEADER), &kept, backing, cx);
    let upkeep = Upkeep {
        kept,
        backing,
        pages: services.pages.clone(),
    };
    host_arrow_windows(&services, backing, cx);
    let opened = cx.open_window(options, |window: &mut Window, cx| {
        let shell = cx.new(|cx| AppShell::new(app.clone(), window, cx));
        if let Some(pages) = &services.pages {
            pages.attach(window);
        }
        window
            .observe_window_appearance(|window, cx| mode::follow_system(window, cx))
            .detach();
        let cleaned = services.clone();
        open_windows::tend(window, cx, upkeep, move |_, cx| {
            OwnWindows::close_all(cx);
            cleaned.shutdown();
        });
        window_root(shell, window, cx)
    });
    let main = match opened {
        Ok(window) => window.into(),
        Err(error) => {
            log::error!("could not open the main window: {error}");
            cx.quit();
            return None;
        }
    };
    end_with(main, &services, cx);
    Some(main)
}

fn host_arrow_windows(
    services: &Arc<AppServices>,
    backing: Backing,
    cx: &mut App,
) {
    if let Some(pages) = services.pages.clone() {
        pages.wear(page_look::look(cx));
        cx.observe_global::<QuiverTheme>(move |cx| pages.wear(page_look::look(cx)))
            .detach();
    }
    let deps = OwnWindowsDeps::of(services, backing);
    OwnWindows::install(deps, cx);
}

fn end_with(
    main: AnyWindowHandle,
    services: &Arc<AppServices>,
    cx: &mut App,
) {
    cx.on_window_closed(open_windows::forget_closed).detach();
    quitting::when_closed(main, cx, quit_soon);
    quitting::when_told(termination::asked_to_end(services.handle()), cx, quit_soon);
    let services = services.clone();
    quitting::clean_up_first(cx, move |cx| {
        open_windows::remember_all(cx);
        OwnWindows::close_all(cx);
        services.shutdown();
    });
}

fn options_of(
    (spec, header): (&WindowSpec, f32),
    kept: &Kept,
    backing: Backing,
    cx: &App,
) -> WindowOptions {
    let sizes = Sizes {
        first: (spec.width.into(), spec.height.into()),
        least: (spec.min_width.into(), spec.min_height.into()),
    };
    let saved = memory::read(kept.store.as_ref(), &kept.key);
    let opening = memory::opening(saved.as_ref(), sizes, cx);
    let overlay = spec.overlay_titlebar();
    WindowOptions {
        window_bounds: Some(opening.bounds),
        display_id: opening.display,
        window_min_size: Some(size(px(spec.min_width as f32), px(spec.min_height as f32))),
        window_background: backing::background_of(backing),
        is_resizable: spec.resizable,
        titlebar: Some(TitlebarOptions {
            title: Some(spec.title.into()),
            appears_transparent: overlay,
            traffic_light_position: overlay.then(|| centred_in(header)),
        }),
        app_id: Some(quiver_platform::APP_IDENTIFIER.to_owned()),
        ..WindowOptions::default()
    }
}
