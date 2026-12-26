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
#[cfg(windows)]
use super::first_picture::show_with_its_first_picture;
use super::placing::{Opening, Standing};
use super::window_buttons::centred_in;
use super::window_care::WindowCare;
use super::{ClosedBy, WindowPlan};
use crate::services::PagesGone;
#[cfg(target_os = "linux")]
use crate::services::X11Windows;

pub fn open_window<V: Render>(
    plan: WindowPlan,
    cx: &mut App,
    on_close: impl Fn(ClosedBy, &mut App) -> Option<PagesGone> + 'static,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> anyhow::Result<AnyWindowHandle> {
    let opening = Opening::of(plan.memory.read().as_ref(), sizes_of(plan.spec), cx);
    let returns_to = opening.returns_to;
    let options = options_of(&plan, opening);
    let opened = cx.open_window(options, |window, cx| {
        #[cfg(windows)]
        show_with_its_first_picture(window, cx);
        #[cfg(target_os = "linux")]
        X11Windows::remember(window.window_handle(), cx);
        let standing = Rc::new(Standing::of(window, cx));
        if let Some(origin) = returns_to {
            standing.stand_at(origin, window);
        }
        let shown = build(window, cx);
        renew_when_events_are_read(standing.clone(), cx);
        let tended = TendedWindow {
            window: window.window_handle(),
            care: cx.new(|cx| WindowCare::new(plan, standing, window, cx)),
            on_close: Rc::new(on_close),
        };
        tend(tended, window, cx);
        window_root(shown, window, cx)
    })?;
    Ok(opened.into())
}

fn renew_when_events_are_read(
    standing: Rc<Standing>,
    cx: &App,
) {
    cx.spawn(async move |_| standing.renew()).detach();
}

fn options_of(
    plan: &WindowPlan,
    opening: Opening,
) -> WindowOptions {
    let spec = plan.spec;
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
