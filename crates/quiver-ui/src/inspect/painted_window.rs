use std::collections::BTreeMap;

use gpui::SharedString;

use super::Node;

#[derive(Debug, Default)]
pub(super) struct PaintedWindow {
    title: SharedString,
    now: BTreeMap<SharedString, Node>,
    before: BTreeMap<SharedString, Node>,
}

impl PaintedWindow {
    pub fn begin(
        &mut self,
        title: SharedString,
    ) {
        self.title = title;
        self.before = std::mem::take(&mut self.now);
    }

    pub fn settle(&mut self) {
        self.before.clear();
    }

    pub fn record(
        &mut self,
        node: Node,
    ) {
        self.before.remove(&node.id);
        self.now.insert(node.id.clone(), node);
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.now.values().chain(self.before.values())
    }

    pub fn title_over(
        &self,
        id: &str,
    ) -> Option<SharedString> {
        self.nodes()
            .any(|node| node.id == id)
            .then(|| self.title.clone())
    }
}
