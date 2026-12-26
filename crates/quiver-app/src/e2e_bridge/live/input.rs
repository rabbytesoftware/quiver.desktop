use super::commands::Reply;
use super::os_mouse;
use super::refusal::Refusal;
use super::target::Target;
use gpui::{px, size, AnyWindowHandle, AppContext as _, AsyncApp, Keystroke, Modifiers};
use quiver_ui::inspect;

fn target(id: &str) -> Result<Target, String> {
    let gone = || format!("no element with id {id:?} was painted in the last frame");
    let node = inspect::find(id).ok_or_else(gone)?;
    let window = inspect::title_over(id).ok_or_else(gone)?;
    if !node.enabled {
        return Err(format!("element {id:?} is disabled"));
    }
    let target = Target {
        window: window.into(),
        x: node.x + node.w / 2.0,
        y: node.y + node.h / 2.0,
    };
    os_mouse::check_in_sight(&target)?;
    Ok(target)
}

fn shown(id: &str) -> Result<Target, Refusal> {
    target(id).map_err(Refusal::NotThereYet)
}

pub fn hover(id: &str) -> Result<(), Refusal> {
    Ok(os_mouse::move_to(&shown(id)?)?)
}

pub fn click(id: &str) -> Result<(), Refusal> {
    Ok(os_mouse::click(&shown(id)?)?)
}

pub fn double_click(id: &str) -> Result<(), Refusal> {
    Ok(os_mouse::double_click(&shown(id)?)?)
}

pub fn right_click(id: &str) -> Result<(), Refusal> {
    Ok(os_mouse::right_click(&shown(id)?)?)
}

pub fn window_over(
    cx: &AsyncApp,
    id: &str,
) -> Option<AnyWindowHandle> {
    let over = inspect::window_over(id)?;
    let asked = cx.update(|cx| cx.windows());
    let told = asked.inspect_err(|error| log::warn!("no windows, the app is gone: {error}"));
    let open = told.ok()?;
    open.into_iter().find(|window| window.window_id() == over)
}

pub fn on_next_frame(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    reply: Reply,
) {
    let told = cx.update_window(window, |_, window, _| {
        window.on_next_frame(|_, _| {
            reply.send(Ok(())).ok();
        });
    });
    if let Err(error) = told {
        log::warn!("no next frame, the window is gone: {error}");
    }
}

pub fn press(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    chord: &str,
) -> Result<(), String> {
    let keystroke = Keystroke::parse(chord).map_err(|e| format!("bad key chord {chord:?}: {e}"))?;
    cx.update_window(window, |_, window, cx| {
        window.dispatch_keystroke(keystroke, cx)
    })
    .map(drop)
    .map_err(|e| e.to_string())
}

pub fn type_text(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    text: &str,
) -> Result<(), String> {
    for ch in text.chars() {
        let keystroke = Keystroke {
            modifiers: Modifiers::none(),
            key: ch.to_string(),
            key_char: Some(ch.to_string()),
        };
        cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(keystroke, cx)
        })
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn scroll(
    id: &str,
    dx: f32,
    dy: f32,
) -> Result<(), Refusal> {
    Ok(os_mouse::scroll(&shown(id)?, dx, dy)?)
}

pub fn resize(
    cx: &mut AsyncApp,
    window: AnyWindowHandle,
    width: f32,
    height: f32,
) -> Result<(), String> {
    cx.update_window(window, |_, window, _| {
        window.resize(size(px(width), px(height)))
    })
    .map_err(|e| e.to_string())
}
