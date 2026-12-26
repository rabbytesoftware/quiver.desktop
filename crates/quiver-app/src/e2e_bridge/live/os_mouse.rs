use std::collections::HashMap;
use std::process::Command;

use quiver_platform::window::MAIN_WINDOW;

use super::target::Target;

const NO_DELAY: &str = "0";
const PIXELS_OF_A_NOTCH: f32 = 40.0;
const MEANS_MORE: &str = r"\.[]{}()*+?^$|";

fn xdotool(args: &[&str]) -> Result<String, String> {
    let out = Command::new("xdotool")
        .args(args)
        .output()
        .map_err(|e| format!("xdotool is required: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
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
    window_titled(MAIN_WINDOW.title)
}

fn only(title: &str) -> String {
    let mut pattern = String::from("^");
    for letter in title.chars() {
        if MEANS_MORE.contains(letter) {
            pattern.push('\\');
        }
        pattern.push(letter);
    }
    pattern.push('$');
    pattern
}

fn window_titled(title: &str) -> Result<String, String> {
    let pid = std::process::id().to_string();
    let found = xdotool(&[
        "search",
        "--onlyvisible",
        "--all",
        "--pid",
        &pid,
        "--name",
        &only(title),
    ])?;
    let first = found.lines().next();
    let id = first.ok_or_else(|| format!("no window titled {title:?} is shown"))?;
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

fn read(
    place: &HashMap<String, i32>,
    key: &str,
) -> Result<i32, String> {
    let value = place.get(key).copied();
    value.ok_or_else(|| format!("no {key} in xwininfo output"))
}

pub fn check_in_sight(target: &Target) -> Result<(), String> {
    let place = window_info(&window_titled(&target.window)?)?;
    let (width, height) = (read(&place, "Width")?, read(&place, "Height")?);
    let (x, y) = target.pixel();
    let is_in_sight = (0..width).contains(&x) && (0..height).contains(&y);
    match is_in_sight {
        true => Ok(()),
        false => Err(format!("{x}, {y} is outside the window: scroll there")),
    }
}

fn to_screen(target: &Target) -> Result<(String, String), String> {
    let window = window_titled(&target.window)?;
    bring_forward(&window)?;
    let place = window_info(&window)?;
    let left = read(&place, "Absolute upper-left X")?;
    let top = read(&place, "Absolute upper-left Y")?;
    let (x, y) = target.pixel();
    Ok(((left + x).to_string(), (top + y).to_string()))
}

pub fn move_to(target: &Target) -> Result<(), String> {
    let (sx, sy) = to_screen(target)?;
    xdotool(&["mousemove", &sx, &sy]).map(drop)
}

pub fn click(target: &Target) -> Result<(), String> {
    move_to(target)?;
    xdotool(&["click", "--delay", NO_DELAY, "1"]).map(drop)
}

pub fn double_click(target: &Target) -> Result<(), String> {
    move_to(target)?;
    xdotool(&["click", "--repeat", "2", "--delay", NO_DELAY, "1"]).map(drop)
}

pub fn right_click(target: &Target) -> Result<(), String> {
    move_to(target)?;
    xdotool(&["click", "--delay", NO_DELAY, "3"]).map(drop)
}

pub fn key(keys: &str) -> Result<(), String> {
    let mut args = vec!["key", "--delay", NO_DELAY];
    args.extend(keys.split_whitespace());
    xdotool(&args).map(drop)
}

pub fn scroll(
    target: &Target,
    dx: f32,
    dy: f32,
) -> Result<(), String> {
    move_to(target)?;
    for (delta, negative, positive) in [(dy, "4", "5"), (dx, "6", "7")] {
        let notches = (delta.abs() / PIXELS_OF_A_NOTCH).ceil() as u32;
        if notches == 0 {
            continue;
        }
        let button = if delta < 0.0 { negative } else { positive };
        xdotool(&[
            "click",
            "--repeat",
            &notches.to_string(),
            "--delay",
            NO_DELAY,
            button,
        ])
        .map(drop)?;
    }
    Ok(())
}
