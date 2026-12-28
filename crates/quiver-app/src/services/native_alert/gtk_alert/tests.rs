use gtk::gdk::prelude::SeatExt as _;
use gtk::glib::translate::{ToGlibPtr as _, ToGlibPtrMut as _};
use gtk::prelude::{IsA, WidgetExtManual as _};

use super::super::shown_words::words_of;
use super::*;

#[test]
fn only_the_button_goes_ahead_and_escape_or_closing_does_not() {
    for (response, expected) in [
        (gtk::ResponseType::Accept, AlertAnswer::Go),
        (gtk::ResponseType::Cancel, AlertAnswer::Cancel),
        (gtk::ResponseType::DeleteEvent, AlertAnswer::Cancel),
    ] {
        assert_eq!(answer_of(response), expected, "{response:?}");
    }
}

#[tokio::test]
async fn a_dialog_ends_when_its_notice_is_let_go() {
    let (forward, asked) = unbounded_channel();
    let (reply, response) = oneshot::channel();
    let notice = AlertNotice {
        title: "Couldn't save a.txt".into(),
        message: None,
        agree: "OK".into(),
    };
    gtk_thread::post(Box::new(move || {
        let dialog = dialog_telling(&notice);
        come_forward_until_let_go(asked, &dialog);
        show_over(&dialog, None, reply);
    }))
    .unwrap();
    forward.send(()).unwrap();
    drop(forward);
    assert_eq!(response.await, Ok(gtk::ResponseType::None));
}

async fn drawn(dialog: impl FnOnce() -> gtk::MessageDialog + Send + 'static) -> Vec<String> {
    let (tell, seen) = oneshot::channel();
    gtk_thread::post(Box::new(move || {
        let dialog = dialog();
        tell.send(words_of(&dialog)).unwrap();
        unsafe { dialog.destroy() };
    }))
    .unwrap();
    seen.await.unwrap()
}

#[tokio::test]
async fn a_notice_and_a_question_draw_their_title_their_whole_text_and_their_buttons() {
    let long = "No room is left on this computer. ".repeat(40);
    for message in [None, Some(long)] {
        let notice = AlertNotice {
            title: "Couldn't install osu!".into(),
            message: message.clone().map(Into::into),
            agree: "OK".into(),
        };
        let title = Some("Couldn't install osu!".to_owned());
        let wanted = [title, message, Some("OK".to_owned())];
        let wanted: Vec<String> = wanted.into_iter().flatten().collect();
        assert_eq!(drawn(move || dialog_telling(&notice)).await, wanted);
    }
    let question = AlertRequest {
        title: "Couldn't start Game".into(),
        message: "PORT: Enter a number.".into(),
        cancel: "Cancel".into(),
        go: "Configure".into(),
        role: AlertRole::Accept,
    };
    let wanted = [
        "Couldn't start Game",
        "PORT: Enter a number.",
        "Cancel",
        "Configure",
    ];
    assert_eq!(drawn(move || dialog_for(&question)).await, wanted);
}

#[test]
fn enter_goes_ahead_unless_something_is_lost() {
    assert_eq!(default_of(AlertRole::Accept), gtk::ResponseType::Accept);
    let losing = default_of(AlertRole::Destructive);
    assert_eq!(losing, gtk::ResponseType::Cancel);
}

fn x_window(window: &impl IsA<gtk::Widget>) -> u32 {
    let window = window.window().and_downcast::<gdkx11::X11Window>().unwrap();
    window.xid().try_into().unwrap()
}

#[tokio::test]
async fn an_alert_takes_the_focus_only_when_its_own_window_has_it() {
    let (tell, seen) = oneshot::channel();
    gtk_thread::post(Box::new(move || {
        let windows = [(); 2].map(|()| gtk::Window::new(gtk::WindowType::Toplevel));
        for window in &windows {
            window.show_now();
            window.display().sync();
        }
        let [parent, other] = windows.each_ref().map(x_window);
        let shown = [other, parent].map(|focused| {
            let focus = InputFocus::connect().unwrap();
            focus.give_to(focused).unwrap();
            let dialog = dialog_saying("Couldn't save a.txt", WARNING);
            show_over(&dialog, Some(parent), oneshot::channel().0);
            dialog.display().sync();
            let has_it = focus.is_inside(x_window(&dialog)).unwrap();
            let look = (dialog.is_modal(), dialog.gets_focus_on_map(), has_it);
            unsafe { dialog.destroy() };
            look
        });
        for window in &windows {
            unsafe { window.destroy() };
        }
        tell.send(shown).unwrap();
    }))
    .unwrap();
    assert_eq!(seen.await, Ok([(false, false, false), (true, true, true)]));
}

fn event(
    kind: EventType,
    dialog: &gtk::MessageDialog,
) -> gtk::gdk::Event {
    let mut event = gtk::gdk::Event::new(kind);
    let window: *mut gtk::gdk::ffi::GdkWindow = dialog.window().to_glib_full();
    let raw: *mut gtk::gdk::ffi::GdkEvent = event.to_glib_none_mut().0;
    unsafe { (*raw).any.window = window };
    event
}

fn key_event(
    kind: EventType,
    pressed: &Key,
    dialog: &gtk::MessageDialog,
) -> gtk::gdk::Event {
    let mut event = event(kind, dialog);
    let raw: *mut gtk::gdk::ffi::GdkEvent = event.to_glib_none_mut().0;
    unsafe {
        (*raw).key.keyval = **pressed;
        (*raw).key.hardware_keycode = u16::try_from(**pressed).unwrap();
    }
    event
}

async fn heard_from(
    act: impl FnOnce(&gtk::MessageDialog, &dyn Fn() -> bool) -> Vec<bool> + Send + 'static
) -> (Vec<bool>, Option<gtk::ResponseType>) {
    let (tell, seen) = oneshot::channel();
    let (reply, response) = oneshot::channel();
    gtk_thread::post(Box::new(move || {
        let dialog = dialog_saying("Couldn't save a.txt", WARNING);
        show_over(&dialog, None, reply);
        let response = RefCell::new(response);
        let answer = RefCell::new(None);
        let has_answered = || {
            let heard = response.borrow_mut().try_recv().ok();
            if heard.is_some() {
                answer.replace(heard);
            }
            answer.borrow().is_some()
        };
        let seen = act(&dialog, &has_answered);
        unsafe { dialog.destroy() };
        tell.send((seen, answer.take())).unwrap();
    }))
    .unwrap();
    seen.await.unwrap()
}

const ACCEPT: gtk::ResponseType = gtk::ResponseType::Accept;

#[tokio::test]
async fn an_answer_by_a_key_waits_until_that_key_is_let_go() {
    let heard = heard_from(|dialog, has_answered| {
        let send = |kind, key: Key| dialog.event(&key_event(kind, &key, dialog));
        send(EventType::KeyPress, key::Shift_L);
        send(EventType::KeyPress, key::Escape);
        dialog.response(ACCEPT);
        let held = has_answered();
        send(EventType::KeyRelease, key::Shift_L);
        let still_held = has_answered();
        send(EventType::KeyRelease, key::Escape);
        vec![held, still_held, has_answered()]
    });
    let (seen, _) = heard.await;
    assert_eq!(seen, [false, false, true]);
}

#[tokio::test]
async fn an_answer_by_a_key_counts_when_the_dialog_loses_the_keyboard() {
    let heard = heard_from(|dialog, has_answered| {
        dialog.event(&key_event(EventType::KeyPress, &key::Return, dialog));
        dialog.response(ACCEPT);
        let held = has_answered();
        dialog.event(&event(EventType::FocusChange, dialog));
        vec![held, has_answered()]
    });
    assert_eq!(heard.await, (vec![false, true], Some(ACCEPT)));
}

#[tokio::test]
async fn a_click_counts_at_once_though_a_key_is_down() {
    let heard = heard_from(|dialog, has_answered| {
        dialog.event(&key_event(EventType::KeyPress, &key::Return, dialog));
        dialog.add_events(gtk::gdk::EventMask::BUTTON_RELEASE_MASK);
        dialog.connect_button_release_event(|dialog, _| {
            dialog.response(ACCEPT);
            glib::Propagation::Stop
        });
        let mut click = event(EventType::ButtonRelease, dialog);
        let mouse = dialog
            .display()
            .default_seat()
            .and_then(|seat| seat.pointer());
        click.set_device(mouse.as_ref());
        gtk::main_do_event(&mut click);
        vec![has_answered()]
    });
    assert_eq!(heard.await, (vec![true], Some(ACCEPT)));
}
