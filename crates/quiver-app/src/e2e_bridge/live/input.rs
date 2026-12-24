use super::commands::Reply;
use super::os_mouse;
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
    Ok(Target {
        window: window.into(),
        x: node.x + node.w / 2.0,
        y: node.y + node.h / 2.0,
    })
}

pub fn check_in_sight(id: &str) -> Result<(), String> {
    os_mouse::check_in_sight(&target(id)?)
}

pub fn hover(id: &str) -> Result<(), String> {
    os_mouse::move_to(&target(id)?)
}

pub fn click(
    id: &str,
    double: bool,
) -> Result<(), String> {
    os_mouse::click(&target(id)?, double)
}

pub fn right_click(id: &str) -> Result<(), String> {
    os_mouse::right_click(&target(id)?)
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
    keys: &str,
) -> Result<(), String> {
    for chord in keys.split_whitespace() {
        let mut keystroke =
            Keystroke::parse(chord).map_err(|e| format!("bad key chord {chord:?}: {e}"))?;
        // GPUI's parsed `enter` carries a "\n" a field would insert as text; the window system's Return does not.
        // (Not enough here: `dispatch_keystroke` simulates an IME and puts the "\n" back, so a single-line field
        // that lets the key propagate still receives it after PressEnter. The search bar ignores that edit.)
        if keystroke.key == "enter" {
            keystroke.key_char = None;
        }
        cx.update_window(window, |_, window, cx| {
            window.dispatch_keystroke(keystroke, cx)
        })
        .map_err(|e| e.to_string())?;
    }
    Ok(())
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
) -> Result<(), String> {
    os_mouse::scroll(&target(id)?, dx, dy)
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
