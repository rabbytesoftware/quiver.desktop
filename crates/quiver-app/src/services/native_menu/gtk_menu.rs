use std::cell::RefCell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use quiver_platform::Tone;
use tokio::sync::oneshot;

use super::{record, MenuAnchor, MenuEntry, Picked};
use crate::services::gtk_thread;

thread_local! {
    static OPEN: RefCell<Option<gtk::Menu>> = const { RefCell::new(None) };
}

pub async fn popup(
    _: MenuAnchor,
    entries: Vec<MenuEntry>,
    tone: Tone,
    _: &gpui::AsyncApp,
) -> Picked {
    let (reply, answer) = oneshot::channel();
    if let Err(e) = gtk_thread::post(Box::new(move || {
        gtk_thread::wear(tone);
        show(entries, reply);
    })) {
        log::warn!("no native context menu: {e}");
        return Picked::Unavailable;
    }
    answer.await.unwrap_or(Picked::Unavailable)
}

fn show(
    entries: Vec<MenuEntry>,
    reply: oneshot::Sender<Picked>,
) {
    let reply = Rc::new(RefCell::new(Some(reply)));
    let answer = {
        let reply = reply.clone();
        move |picked: Picked| {
            if let Some(tx) = reply.borrow_mut().take() {
                let _ = tx.send(picked);
            }
        }
    };
    let menu = gtk::Menu::new();
    let labels = entries.clone();
    for (ix, entry) in entries.into_iter().enumerate() {
        match entry {
            MenuEntry::Separator => menu.append(&gtk::SeparatorMenuItem::new()),
            MenuEntry::Item(label) => {
                let item = gtk::MenuItem::with_label(&label);
                let answer = answer.clone();
                item.connect_activate(move |_| answer(Picked::Item(ix)));
                menu.append(&item);
            }
        }
    }
    menu.connect_deactivate(move |_| {
        let answer = answer.clone();
        glib::idle_add_local_once(move || {
            answer(Picked::Dismissed);
            OPEN.with(|open| open.borrow_mut().take());
            record::closed();
        });
    });
    menu.show_all();
    #[allow(deprecated)]
    menu.popup_easy(3, gtk::current_event_time());
    OPEN.with(|open| *open.borrow_mut() = Some(menu));
    record::opened(&labels);
}
