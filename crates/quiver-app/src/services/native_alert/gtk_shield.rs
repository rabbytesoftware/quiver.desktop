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
    match WindowShield::over(parent) {
        Ok(shield) => drop(listen(shield, dialog)),
        Err(error) => log::warn!("nothing keeps clicks from a window: {error}"),
    }
}

fn listen(
    shield: WindowShield,
    dialog: &gtk::MessageDialog,
) -> Hearing {
    let (shielded, hearing) = (dialog.downgrade(), Hearing::default());
    let own = Rc::clone(&hearing);
    let source = glib::unix_fd_add_local(
        shield.descriptor(),
        glib::IOCondition::IN | glib::IOCondition::HUP | glib::IOCondition::ERR,
        move |_, _| hear(shield.take_clicks(), &shielded, &own),
    );
    hearing.set(Some(source));
    let ending = Rc::clone(&hearing);
    dialog.connect_destroy(move |_| {
        if let Some(source) = ending.take() {
            source.remove();
        }
    });
    hearing
}

pub(super) fn bring_forward(dialog: &gtk::MessageDialog) {
    let window = dialog.window().and_downcast::<gdkx11::X11Window>();
    let Some(window) = window else {
        return dialog.present();
    };
    dialog.present_with_time(gdkx11::functions::x11_get_server_time(&window));
}

fn hear(
    clicks: quiver_platform::Result<usize>,
    dialog: &glib::WeakRef<gtk::MessageDialog>,
    hearing: &Hearing,
) -> glib::ControlFlow {
    let clicks = match clicks {
        Ok(clicks) => clicks,
        Err(error) => {
            log::warn!("a click behind an alert isn't heard any more: {error}");
            hearing.set(None);
            return glib::ControlFlow::Break;
        }
    };
    if let Some(dialog) = dialog.upgrade().filter(|_| clicks > 0) {
        bring_forward(&dialog);
    }
    glib::ControlFlow::Continue
}

#[cfg(test)]
mod tests {
    use gtk::prelude::WidgetExtManual as _;
    use tokio::sync::oneshot;

    use super::*;
    use crate::services::gtk_thread;

    fn dialog() -> gtk::MessageDialog {
        gtk::MessageDialog::new(
            None::<&gtk::Window>,
            gtk::DialogFlags::MODAL,
            gtk::MessageType::Warning,
            gtk::ButtonsType::Ok,
            "Couldn't save a.txt",
        )
    }

    async fn on_the_gtk_thread<Seen: Send + 'static>(
        look: impl FnOnce() -> Seen + Send + 'static
    ) -> Seen {
        let (tell, seen) = oneshot::channel();
        let job = move || {
            tell.send(look()).ok();
        };
        gtk_thread::post(Box::new(job)).unwrap();
        seen.await.unwrap()
    }

    #[tokio::test]
    async fn the_shield_is_heard_until_its_dialog_ends() {
        let ended = on_the_gtk_thread(|| {
            let parent = gtk::Window::new(gtk::WindowType::Toplevel);
            parent.realize();
            let window = parent.window().and_downcast::<gdkx11::X11Window>().unwrap();
            parent.display().sync();
            let shield = WindowShield::over(window.xid().try_into().unwrap()).unwrap();
            let dialog = dialog();
            let hearing = listen(shield, &dialog);
            let id = hearing.take().unwrap();
            let source = glib::MainContext::default().find_source_by_id(&id).unwrap();
            hearing.set(Some(id));
            let before = source.is_destroyed();
            unsafe { dialog.destroy() };
            [before, source.is_destroyed()]
        });
        assert_eq!(ended.await, [false, true]);
    }

    #[tokio::test]
    async fn a_click_brings_the_dialog_forward_and_a_broken_connection_is_let_go() {
        let seen = on_the_gtk_thread(|| {
            let (dialog, hearing) = (dialog(), Hearing::default());
            let shielded = dialog.downgrade();
            let still = hear(Ok(0), &shielded, &hearing);
            let before = dialog.is_visible();
            let clicked = hear(Ok(1), &shielded, &hearing);
            let after = dialog.is_visible();
            let source = glib::idle_add_local(|| glib::ControlFlow::Break);
            hearing.set(Some(source));
            let broken = quiver_platform::Error::XServer("gone".to_owned());
            let ended = hear(Err(broken), &shielded, &hearing);
            unsafe { dialog.destroy() };
            let flows = [still, clicked, ended].map(|flow| flow == glib::ControlFlow::Continue);
            (flows, [before, after], hearing.take().is_none())
        });
        assert_eq!(seen.await, ([true, true, false], [false, true], true));
    }
}
