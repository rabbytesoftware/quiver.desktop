use std::rc::Rc;

use gpui::{
    px, size, AnyWindowHandle, App, AppContext as _, Entity, Render, TitlebarOptions, Window,
    WindowOptions,
};
use quiver_platform::placement::{Size, Sizes};
use quiver_platform::window::WindowSpec;
use quiver_ui::window_root;

use super::backing::background_of;
use super::closing::{tend, TendedWindow};
use super::placing::Opening;
use super::window_buttons::centred_in;
use super::window_care::WindowCare;
use super::{ClosedBy, WindowPlan};
#[cfg(target_os = "linux")]
use crate::services::{native_alert::AlertParents, Arrival};

pub fn open_window<V: Render>(
    plan: WindowPlan,
    cx: &mut App,
    on_close: impl Fn(ClosedBy, &mut App) + 'static,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> anyhow::Result<AnyWindowHandle> {
    let options = options_of(&plan, cx);
    #[cfg(target_os = "linux")]
    let arrival = Arrival::expected();
    let opened: AnyWindowHandle = cx
        .open_window(options, |window, cx| {
            let shown = build(window, cx);
            let tended = TendedWindow {
                window: window.window_handle(),
                care: cx.new(|cx| WindowCare::new(plan, window, cx)),
                on_close: Rc::new(on_close),
            };
            tend(tended, window, cx);
            window_root(shown, window, cx)
        })?
        .into();
    #[cfg(target_os = "linux")]
    AlertParents::remember(opened, arrival, cx);
    Ok(opened)
}

fn options_of(
    plan: &WindowPlan,
    cx: &mut App,
) -> WindowOptions {
    let spec = plan.spec;
    let opening = Opening::of(plan.memory.read().as_ref(), sizes_of(spec), cx);
    let overlay = spec.overlay_titlebar();
    WindowOptions {
        window_bounds: Some(opening.bounds),
        display_id: opening.display,
        window_min_size: Some(size(px(spec.min_width as f32), px(spec.min_height as f32))),
        window_background: background_of(plan.backing),
        is_resizable: spec.resizable,
        titlebar: Some(TitlebarOptions {
            title: Some(plan.title.clone().into()),
            appears_transparent: overlay,
            traffic_light_position: overlay.then(|| centred_in(plan.header)),
        }),
        app_id: Some(quiver_platform::APP_IDENTIFIER.to_owned()),
        ..WindowOptions::default()
    }
}

fn sizes_of(spec: &WindowSpec) -> Sizes {
    Sizes {
        first: Size {
            width: spec.width.into(),
            height: spec.height.into(),
        },
        least: Size {
            width: spec.min_width.into(),
            height: spec.min_height.into(),
        },
    }
}
