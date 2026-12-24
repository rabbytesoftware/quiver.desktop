use std::sync::Mutex;

use super::MenuEntry;

#[derive(Clone, Default, serde::Serialize)]
pub struct MenuRecord {
    pub shown: usize,
    pub open: bool,
    pub items: Vec<String>,
}

static RECORD: Mutex<MenuRecord> = Mutex::new(MenuRecord {
    shown: 0,
    open: false,
    items: Vec::new(),
});

pub fn record() -> MenuRecord {
    RECORD.lock().map(|r| r.clone()).unwrap_or_default()
}

pub(super) fn opened(entries: &[MenuEntry]) {
    if let Ok(mut r) = RECORD.lock() {
        r.shown += 1;
        crate::e2e_bridge::signal(&format!("menu.native.open.{}", r.shown));
        r.open = true;
        r.items = entries
            .iter()
            .map(|e| match e {
                MenuEntry::Item(label) => label.clone(),
                MenuEntry::Separator => "-".to_owned(),
            })
            .collect();
    }
}

pub(super) fn closed() {
    if let Ok(mut r) = RECORD.lock() {
        r.open = false;
        crate::e2e_bridge::signal(&format!("menu.native.closed.{}", r.shown));
    }
}
