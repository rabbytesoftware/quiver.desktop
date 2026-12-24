use std::cell::RefCell;
use std::rc::Rc;

use gpui::Point;
use gtk::glib;
use gtk::prelude::*;
use quiver_platform::Tone;
use quiver_ui::MenuLine;
use tokio::sync::oneshot;

use super::{record, MenuAnchor, Picked};
use crate::services::gtk_thread;

const RIGHT_BUTTON: u32 = 3;
const BY_KEYBOARD: u32 = 0;
const KEPT_ON_THE_SCREEN: bool = true;

thread_local! {
    static OPEN: RefCell<Option<gtk::Menu>> = const { RefCell::new(None) };
}

type Answer = Rc<dyn Fn(Picked)>;

pub async fn popup(
    anchor: MenuAnchor,
    lines: Vec<MenuLine>,
    tone: Tone,
    _: &gpui::AsyncApp,
) -> Picked {
    let (reply, answer) = oneshot::channel();
    let posted = gtk_thread::post(Box::new(move || {
        gtk_thread::wear(tone);
        show(&lines, anchor.on_screen(), answer_once(reply));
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
    corner: Option<Point<f32>>,
    answer: Answer,
) {
    let menu = gtk::Menu::new();
    fill(&menu, 0, lines, &answer);
    menu.connect_deactivate(move |_| {
        let answer = answer.clone();
        glib::idle_add_local_once(move || dismissed(&answer));
    });
    menu.show_all();
    pop_up(&menu, corner);
    OPEN.with(|open| *open.borrow_mut() = Some(menu));
    record::opened(lines);
}

#[allow(deprecated)]
fn pop_up(
    menu: &gtk::Menu,
    corner: Option<Point<f32>>,
) {
    let Some(corner) = corner else {
        return menu.popup_easy(RIGHT_BUTTON, gtk::current_event_time());
    };
    let nothing = None::<&gtk::Widget>;
    let place = move |menu: &gtk::Menu, x: &mut i32, y: &mut i32| {
        let scale = menu.scale_factor() as f32;
        *x = (corner.x / scale).round() as i32;
        *y = (corner.y / scale).round() as i32;
        KEPT_ON_THE_SCREEN
    };
    menu.popup(
        nothing,
        nothing,
        place,
        BY_KEYBOARD,
        gtk::current_event_time(),
    );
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
        MenuLine::Heading(label) | MenuLine::Off(label) => {
            let inert = gtk::MenuItem::with_label(label);
            inert.set_sensitive(false);
            menu.append(&inert);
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
