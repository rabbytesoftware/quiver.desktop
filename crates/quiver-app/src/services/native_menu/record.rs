use std::sync::{Mutex, PoisonError};

use super::MenuEntry;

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

pub(super) fn opened(entries: &[MenuEntry]) {
    let mut record = RECORD.lock().unwrap_or_else(PoisonError::into_inner);
    record.shown += 1;
    record.open = true;
    record.items = entries.iter().map(label_of).collect();
    crate::e2e_bridge::signal(&format!("menu.native.open.{}", record.shown));
}

pub(super) fn closed() {
    let mut record = RECORD.lock().unwrap_or_else(PoisonError::into_inner);
    record.open = false;
    crate::e2e_bridge::signal(&format!("menu.native.closed.{}", record.shown));
}

fn label_of(entry: &MenuEntry) -> String {
    match entry {
        MenuEntry::Item(label) | MenuEntry::Checked(label) => label.clone(),
        MenuEntry::Separator => SEPARATOR.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_names_every_entry_as_the_menu_shows_it() {
        let entries = [
            MenuEntry::Item("Open".into()),
            MenuEntry::Separator,
            MenuEntry::Checked("Dark".into()),
        ];
        assert_eq!(entries.each_ref().map(label_of), ["Open", "-", "Dark"]);
    }
}
