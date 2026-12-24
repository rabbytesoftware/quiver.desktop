use std::process::Command;

use crate::support::screen::Rect;

const NO_DELAY: &str = "0";

fn run(
    program: &str,
    args: &[&str],
) {
    let done = Command::new(program).args(args).output().expect(program);
    assert!(
        done.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&done.stderr)
    );
}

pub fn close(title: &str) {
    run("wmctrl", &["-F", "-c", title]);
}

pub fn place(
    title: &str,
    at: Rect,
) {
    let place = format!("0,{},{},{},{}", at.x, at.y, at.width, at.height);
    run("wmctrl", &["-F", "-r", title, "-e", &place]);
}

pub fn click_at(
    x: i32,
    y: i32,
) {
    let (x, y) = (x.to_string(), y.to_string());
    run(
        "xdotool",
        &["mousemove", &x, &y, "click", "--delay", NO_DELAY, "1"],
    );
}
