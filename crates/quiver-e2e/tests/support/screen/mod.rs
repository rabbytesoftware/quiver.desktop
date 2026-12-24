mod rect;
mod titled_window;
mod tree;

pub use rect::Rect;
pub use titled_window::TitledWindow;

use tree::Tree;

use super::events::x_events::XEvents;

pub fn windows_titled(title: &str) -> Vec<TitledWindow> {
    let tree = Tree::of_the_screen();
    let windows = tree.all().into_iter();
    windows
        .filter(|window| tree.title(*window).as_deref() == Some(title))
        .filter_map(|window| TitledWindow::of(&tree, window))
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
