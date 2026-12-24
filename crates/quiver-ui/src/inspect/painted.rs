use std::collections::BTreeMap;

use gpui::{SharedString, WindowId};

use super::painted_window::PaintedWindow;
use super::Node;

#[derive(Debug, Default)]
pub(super) struct Painted {
    frames: u64,
    windows: BTreeMap<u64, PaintedWindow>,
}

impl Painted {
    pub const fn nothing() -> Self {
        Self {
            frames: 0,
            windows: BTreeMap::new(),
        }
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    pub fn begin(
        &mut self,
        window: WindowId,
        title: SharedString,
    ) {
        self.frames += 1;
        self.window(window).begin(title);
    }

    pub fn settle(
        &mut self,
        window: WindowId,
    ) {
        self.window(window).settle();
    }

    pub fn record(
        &mut self,
        window: WindowId,
        node: Node,
    ) {
        self.window(window).record(node);
    }

    pub fn forget(
        &mut self,
        window: WindowId,
    ) {
        self.windows.remove(&window.as_u64());
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.windows.values().flat_map(PaintedWindow::nodes)
    }

    pub fn title_over(
        &self,
        id: &str,
    ) -> Option<SharedString> {
        let mut windows = self.windows.values();
        windows.find_map(|window| window.title_over(id))
    }

    pub fn window_over(
        &self,
        id: &str,
    ) -> Option<WindowId> {
        let mut windows = self.windows.iter();
        let over = windows.find(|(_, window)| window.title_over(id).is_some());
        over.map(|(window, _)| WindowId::from(*window))
    }

    fn window(
        &mut self,
        window: WindowId,
    ) -> &mut PaintedWindow {
        self.windows.entry(window.as_u64()).or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::super::Kind;
    use super::*;

    const MAIN: u64 = 1;
    const ARROW: u64 = 2;

    fn node(id: &str) -> Node {
        Node {
            id: id.to_owned().into(),
            kind: Kind::Button,
            label: SharedString::default(),
            enabled: true,
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
            state: SharedString::default(),
        }
    }

    fn draw(
        painted: &mut Painted,
        window: u64,
        ids: &[&str],
    ) {
        painted.begin(WindowId::from(window), format!("window {window}").into());
        for id in ids {
            painted.record(WindowId::from(window), node(id));
        }
    }

    fn ids(painted: &Painted) -> Vec<String> {
        let mut ids: Vec<String> = painted.nodes().map(|node| node.id.to_string()).collect();
        ids.sort();
        ids
    }

    #[test]
    fn a_frame_of_one_window_leaves_what_the_other_shows() {
        let mut painted = Painted::nothing();
        draw(&mut painted, ARROW, &["stop"]);
        for _ in 0..3 {
            draw(&mut painted, MAIN, &["home"]);
            painted.settle(WindowId::from(MAIN));
        }
        assert_eq!(ids(&painted), ["home", "stop"]);
        assert_eq!(painted.frames(), 4);
    }

    #[test]
    fn what_a_frame_no_longer_draws_is_gone_once_it_is_whole() {
        let mut painted = Painted::nothing();
        draw(&mut painted, MAIN, &["start", "name"]);
        draw(&mut painted, MAIN, &["name"]);
        assert_eq!(ids(&painted), ["name", "start"]);
        painted.settle(WindowId::from(MAIN));
        assert_eq!(ids(&painted), ["name"]);
    }

    #[test]
    fn an_element_is_known_with_its_window_until_that_closes() {
        let mut painted = Painted::nothing();
        draw(&mut painted, MAIN, &["home"]);
        draw(&mut painted, ARROW, &["stop"]);
        let title = |painted: &Painted, id: &str| painted.title_over(id).map(String::from);
        assert_eq!(title(&painted, "home").as_deref(), Some("window 1"));
        assert_eq!(title(&painted, "stop").as_deref(), Some("window 2"));
        let arrow = WindowId::from(ARROW);
        assert_eq!(painted.window_over("stop"), Some(arrow));
        painted.forget(arrow);
        assert_eq!(title(&painted, "stop"), None);
        assert_eq!(painted.window_over("stop"), None);
        assert_eq!(ids(&painted), ["home"]);
    }
}
