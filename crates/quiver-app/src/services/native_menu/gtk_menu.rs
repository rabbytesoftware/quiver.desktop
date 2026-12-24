use std::cell::RefCell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use quiver_platform::Tone;
use quiver_ui::MenuLine;
use tokio::sync::oneshot;

use super::{record, MenuAnchor, Picked};
use crate::services::gtk_thread;

const RIGHT_BUTTON: u32 = 3;

thread_local! {
    static OPEN: RefCell<Option<gtk::Menu>> = const { RefCell::new(None) };
}

type Answer = Rc<dyn Fn(Picked)>;

pub async fn popup(
    _: MenuAnchor,
    lines: Vec<MenuLine>,
    tone: Tone,
    _: &gpui::AsyncApp,
) -> Picked {
    let (reply, answer) = oneshot::channel();
    let posted = gtk_thread::post(Box::new(move || {
        gtk_thread::wear(tone);
        show(&lines, answer_once(reply));
    }));
    if let Err(error) = posted {
        log::warn!("no native context menu: {error}");
        return Picked::Unavailable;
    }
    answer.await.unwrap_or(Picked::Unavailable)
}

fn answer_once(reply: oneshot::Sender<Picked>) -> Answer {
    let reply = RefCell::new(Some(reply));
    Rc::new(move |picked| {
        if let Some(reply) = reply.borrow_mut().take() {
            reply.send(picked).ok();
        }
    })
}

fn show(
    lines: &[MenuLine],
    answer: Answer,
) {
    let menu = gtk::Menu::new();
    fill(&menu, 0, lines, &answer);
    menu.connect_deactivate(move |_| {
        let answer = answer.clone();
        glib::idle_add_local_once(move || dismissed(&answer));
    });
    menu.show_all();
    #[allow(deprecated)]
    menu.popup_easy(RIGHT_BUTTON, gtk::current_event_time());
    OPEN.with(|open| *open.borrow_mut() = Some(menu));
    record::opened(lines);
}

fn fill(
    menu: &gtk::Menu,
    first: usize,
    lines: &[MenuLine],
    answer: &Answer,
) {
    let mut position = first;
    for line in lines {
        add(menu, position, line, answer);
        position += MenuLine::read_down(std::slice::from_ref(line)).len();
    }
}

fn add(
    menu: &gtk::Menu,
    position: usize,
    line: &MenuLine,
    answer: &Answer,
) {
    match line {
        MenuLine::Heading(label) => {
            let heading = gtk::MenuItem::with_label(label);
            heading.set_sensitive(false);
            menu.append(&heading);
        }
        MenuLine::Item(label) => {
            append(menu, position, &gtk::MenuItem::with_label(label), answer);
        }
        MenuLine::Checked(label) => {
            let item = gtk::CheckMenuItem::with_label(label);
            item.set_active(true);
            append(menu, position, &item, answer);
        }
        MenuLine::Submenu(label, lines) => {
            let (item, inside) = (gtk::MenuItem::with_label(label), gtk::Menu::new());
            fill(&inside, position + 1, lines, answer);
            item.set_submenu(Some(&inside));
            menu.append(&item);
        }
        MenuLine::Separator => menu.append(&gtk::SeparatorMenuItem::new()),
    }
}

fn append(
    menu: &gtk::Menu,
    position: usize,
    item: &impl IsA<gtk::MenuItem>,
    answer: &Answer,
) {
    let answer = answer.clone();
    item.connect_activate(move |_| answer(Picked::Item(position)));
    menu.append(item);
}

fn dismissed(answer: &Answer) {
    answer(Picked::Dismissed);
    OPEN.with(|open| open.borrow_mut().take());
    record::closed();
}
