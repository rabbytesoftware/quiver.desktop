use std::process::Command;

use crate::support::app::App;
use crate::support::events::wait::{within, SHORT};
use crate::support::events::x_events::XEvents;
use crate::support::screen::window_titled;

const MAIN: &str = "Quiver";
const TO_THE_BUTTON_THAT_GOES_ON: &str = "Tab Return";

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
