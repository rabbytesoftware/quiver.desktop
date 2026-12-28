use std::process::Command;

use crate::support::app::App;
use crate::support::events::wait::{within, SHORT};
use crate::support::events::x_events::XEvents;
use crate::support::screen::window_titled;

const MAIN: &str = "Quiver";
const TO_THE_BUTTON_THAT_GOES_ON: &str = "Tab Return";
const THE_ONLY_BUTTON: &str = "Return";
const NEXT_LINE: &str = "\n";

fn active_window() -> Option<u32> {
    let asked = Command::new("xdotool").arg("getactivewindow").output();
    let asked = asked.expect("run xdotool");
    String::from_utf8_lossy(&asked.stdout).trim().parse().ok()
}

async fn shown_over(main: u32) {
    let events = XEvents::of_the_screen();
    while active_window().is_none_or(|window| window == main) {
        events.next().await;
    }
}

pub async fn agree(app: &mut App) {
    let main = window_titled(MAIN).id;
    within("the system's question to be shown", SHORT, shown_over(main)).await;
    let pressed = app.bridge.os_key(TO_THE_BUTTON_THAT_GOES_ON).await;
    pressed.expect("agree to the question");
}

async fn closed_over(main: u32) {
    let events = XEvents::of_the_screen();
    while active_window() != Some(main) {
        events.next().await;
    }
}

pub async fn shown(
    app: &mut App,
    words: &[&str],
) {
    let words = words.join(NEXT_LINE);
    app.signal(&format!("alert.native.open:{words}")).await;
    let main = window_titled(MAIN).id;
    within("the system's alert to be in front", SHORT, shown_over(main)).await;
}

pub async fn close(app: &mut App) {
    let main = window_titled(MAIN).id;
    let pressed = app.bridge.os_key(THE_ONLY_BUTTON).await;
    pressed.expect("press OK");
    let what = "the main window to have the keyboard again";
    within(what, SHORT, closed_over(main)).await;
}
