use std::collections::HashMap;
use std::process::Command;

use quiver_platform::window::MAIN_WINDOW;

fn xdotool(args: &[&str]) -> Result<String, String> {
    let out = Command::new("xdotool")
        .args(args)
        .output()
        .map_err(|e| format!("xdotool is required: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

fn window_info(id: &str) -> Result<HashMap<String, i32>, String> {
    let info = Command::new("xwininfo")
        .args(["-id", id])
        .output()
        .map_err(|e| format!("xwininfo is required: {e}"))?;
    Ok(String::from_utf8_lossy(&info.stdout)
        .lines()
        .filter_map(|l| {
            let (key, value) = l.trim().split_once(':')?;
            Some((key.to_owned(), value.trim().parse::<i32>().ok()?))
        })
        .collect())
}

pub(super) fn main_window() -> Result<String, String> {
    let pid = std::process::id().to_string();
    let title = format!("^{}$", MAIN_WINDOW.title);
    let found = xdotool(&[
        "search",
        "--onlyvisible",
        "--all",
        "--pid",
        &pid,
        "--name",
        &title,
    ])?;
    let id = found.lines().next().ok_or("the main window isn't shown")?;
    Ok(id.trim().to_owned())
}

fn is_active(id: &str) -> bool {
    xdotool(&["getactivewindow"]).is_ok_and(|active| active.trim() == id)
}

fn bring_forward(id: &str) -> Result<(), String> {
    if is_active(id) {
        return Ok(());
    }
    xdotool(&["windowactivate", "--sync", id]).map(drop)
}

fn window_origin() -> Result<(i32, i32), String> {
    let main = main_window()?;
    bring_forward(&main)?;
    let place = window_info(&main)?;
    let read = |key: &str| {
        place
            .get(key)
            .copied()
            .ok_or_else(|| format!("no {key} in xwininfo output"))
    };
    Ok((
        read("Absolute upper-left X")?,
        read("Absolute upper-left Y")?,
    ))
}

fn to_screen(
    x: f32,
    y: f32,
) -> Result<(String, String), String> {
    let (ox, oy) = window_origin()?;
    Ok((
        (ox + x.round() as i32).to_string(),
        (oy + y.round() as i32).to_string(),
    ))
}

pub fn move_to(
    x: f32,
    y: f32,
) -> Result<(), String> {
    let (sx, sy) = to_screen(x, y)?;
    xdotool(&["mousemove", &sx, &sy]).map(drop)
}

pub fn click(
    x: f32,
    y: f32,
    double: bool,
) -> Result<(), String> {
    move_to(x, y)?;
    let repeat = if double { "2" } else { "1" };
    xdotool(&["click", "--repeat", repeat, "--delay", "20", "1"]).map(drop)
}

pub fn right_click(
    x: f32,
    y: f32,
) -> Result<(), String> {
    move_to(x, y)?;
    xdotool(&["click", "3"]).map(drop)
}

pub fn key(keys: &str) -> Result<(), String> {
    let mut args = vec!["key", "--delay", "80"];
    args.extend(keys.split_whitespace());
    xdotool(&args).map(drop)
}

pub fn scroll(
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
) -> Result<(), String> {
    move_to(x, y)?;
    for (delta, negative, positive) in [(dy, "4", "5"), (dx, "6", "7")] {
        let notches = (delta.abs() / 40.0).ceil() as u32;
        if notches == 0 {
            continue;
        }
        let button = if delta < 0.0 { negative } else { positive };
        xdotool(&["click", "--repeat", &notches.to_string(), button]).map(drop)?;
    }
    Ok(())
}
