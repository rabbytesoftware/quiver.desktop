mod rect;
mod titled_window;
mod tree_line;

use std::process::Command;

pub use rect::Rect;
pub use titled_window::TitledWindow;

use tree_line::TreeLine;

use super::events::x_events::XEvents;

fn is_shown_as(
    line: &TreeLine,
    title: &str,
) -> bool {
    line.title == Some(title) && line.can_be_a_page() && line.is_viewable()
}

pub fn windows_titled(title: &str) -> Vec<TitledWindow> {
    let out = Command::new("xwininfo")
        .args(["-root", "-tree"])
        .output()
        .expect("run xwininfo");
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<TreeLine> = text.lines().filter_map(TreeLine::parse).collect();
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| is_shown_as(line, title))
        .map(|(at, line)| TitledWindow::of(line, &lines[at + 1..]))
        .collect()
}

pub fn window_titled(title: &str) -> TitledWindow {
    let mut windows = windows_titled(title);
    assert_eq!(windows.len(), 1, "one window titled {title:?}: {windows:?}");
    windows.remove(0)
}

pub async fn until_shown(
    title: &str,
    holds: impl Fn(&[TitledWindow]) -> bool,
) {
    let mut events = XEvents::of_the_screen();
    loop {
        let windows = windows_titled(title);
        if holds(&windows) {
            return;
        }
        let unwatched = windows.iter().filter(|window| events.watch(window.id));
        if unwatched.count() == 0 {
            events.next().await;
        }
    }
}
