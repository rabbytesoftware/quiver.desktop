use std::cell::Cell;
use std::rc::Rc;

use gtk::glib;
use gtk::glib::prelude::{CastNone as _, ObjectExt as _};
use gtk::prelude::{GtkWindowExt as _, WidgetExt as _};
use quiver_platform::linux::WindowShield;

type Hearing = Rc<Cell<Option<glib::SourceId>>>;

pub(super) fn shield_until_it_ends(
    dialog: &gtk::MessageDialog,
    parent: u32,
) {
    let shield = match WindowShield::over(parent) {
        Ok(shield) => shield,
        Err(error) => return log::warn!("nothing keeps clicks from a window: {error}"),
    };
    let (shielded, hearing) = (dialog.downgrade(), Hearing::default());
    let own = Rc::clone(&hearing);
    let source = glib::unix_fd_add_local(
        shield.descriptor(),
        glib::IOCondition::IN | glib::IOCondition::HUP | glib::IOCondition::ERR,
        move |_, _| hear(&shield, &shielded, &own),
    );
    hearing.set(Some(source));
    dialog.connect_destroy(move |_| {
        if let Some(source) = hearing.take() {
            source.remove();
        }
    });
}

pub(super) fn bring_forward(dialog: &gtk::MessageDialog) {
    let window = dialog.window().and_downcast::<gdkx11::X11Window>();
    let Some(window) = window else {
        return dialog.present();
    };
    dialog.present_with_time(gdkx11::functions::x11_get_server_time(&window));
}

fn hear(
    shield: &WindowShield,
    dialog: &glib::WeakRef<gtk::MessageDialog>,
    hearing: &Hearing,
) -> glib::ControlFlow {
    let clicks = match shield.take_clicks() {
        Ok(clicks) => clicks,
        Err(error) => {
            log::warn!("a click behind an alert isn't heard any more: {error}");
            drop(hearing.take());
            return glib::ControlFlow::Break;
        }
    };
    if let Some(dialog) = dialog.upgrade().filter(|_| clicks > 0) {
        bring_forward(&dialog);
    }
    glib::ControlFlow::Continue
}
