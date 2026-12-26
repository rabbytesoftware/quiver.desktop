use std::sync::{Mutex, PoisonError};

use quiver_ui::MenuLine;

const SEPARATOR: &str = "-";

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
    RECORD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

pub(super) fn opened(lines: &[MenuLine]) {
    let mut record = RECORD.lock().unwrap_or_else(PoisonError::into_inner);
    record.shown += 1;
    record.open = true;
    record.items = MenuLine::read_down(lines)
        .into_iter()
        .map(label_of)
        .collect();
    crate::e2e_bridge::signal(&format!("menu.native.open.{}", record.shown));
}

pub(super) fn closed() {
    let mut record = RECORD.lock().unwrap_or_else(PoisonError::into_inner);
    record.open = false;
    crate::e2e_bridge::signal(&format!("menu.native.closed.{}", record.shown));
}

fn label_of(line: &MenuLine) -> String {
    match line {
        MenuLine::Heading(label)
        | MenuLine::Item(label)
        | MenuLine::Off(label)
        | MenuLine::Checked(label)
        | MenuLine::Submenu(label, _) => label.to_string(),
        MenuLine::Separator => SEPARATOR.to_owned(),
    }
}
