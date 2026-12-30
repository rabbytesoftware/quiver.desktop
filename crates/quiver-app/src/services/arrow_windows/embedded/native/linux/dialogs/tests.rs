use std::cell::Cell;

use gtk::glib::prelude::ObjectExt as _;
use gtk::prelude::{ContainerExt as _, DialogExt as _, WidgetExt as _};
use gtk::ResponseType;
use quiver_platform::DialogWords;

use super::*;
use crate::services::gtk_thread;

const ADDRESS: &str = "http://page.localhost/";
const HEADLINE: &str = "text";
const ASKS_TEN_TIMES: &str = "for (let n = 0; n < 10; n++) alert(n); document.title = 'over'";

struct PageRun {
    headlines: Vec<String>,
    title: String,
}

fn speaker() -> PageSpeaker {
    PageSpeaker {
        name: "DOOM".to_owned(),
        words: DialogWords {
            agree: "OK".to_owned(),
            cancel: "Cancel".to_owned(),
        },
    }
}

fn run_page(
    script: &str,
    act: impl Fn(&Dialogs) + Copy + 'static,
    done: oneshot::Sender<PageRun>,
) {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    let view = WebView::new();
    window.add(&view);
    window.show_all();
    let headlines = Rc::new(RefCell::new(Vec::new()));
    let own = Rc::new(RefCell::new(None::<Rc<Dialogs>>));
    let (asked, seen) = (own.clone(), headlines.clone());
    view.connect_script_dialog(move |_, _| {
        let (asked, seen) = (asked.clone(), seen.clone());
        glib::idle_add_local_once(move || {
            let Some(dialogs) = asked.borrow().clone() else {
                return;
            };
            let headline = dialogs.open.borrow().as_ref().map(headline_of);
            seen.borrow_mut().extend(headline);
            act(&dialogs);
        });
        false
    });
    own.replace(Some(Dialogs::on(&view, None, speaker())));
    let done = Cell::new(Some(done));
    view.connect_title_notify(move |view| {
        let run = PageRun {
            headlines: headlines.take(),
            title: view.title().unwrap_or_default().into(),
        };
        if let Some(done) = done.take() {
            done.send(run).ok();
        }
        own.take();
        window.hide();
    });
    view.load_html(&format!("<script>{script}</script>"), Some(ADDRESS));
}

fn headline_of(open: &OpenDialog) -> String {
    open.dialog.property(HEADLINE)
}

async fn page(
    script: &'static str,
    act: impl Fn(&Dialogs) + Copy + Send + 'static,
) -> (Vec<String>, String) {
    let (done, run) = oneshot::channel();
    gtk_thread::post(Box::new(move || run_page(script, act, done))).unwrap();
    let run = run.await.unwrap();
    (run.headlines, run.title)
}

fn press(
    response: ResponseType,
    dialogs: &Dialogs,
) {
    let open = dialogs
        .open
        .borrow()
        .as_ref()
        .map(|open| open.dialog.clone());
    if let Some(dialog) = open {
        dialog.response(response);
    }
}

#[tokio::test]
async fn a_page_hears_what_was_pressed_and_its_dialog_has_the_arrow_s_name() {
    let accept = |dialogs: &Dialogs| press(ResponseType::Accept, dialogs);
    let cancel = |dialogs: &Dialogs| press(ResponseType::Cancel, dialogs);
    let once = |title: &str| (vec!["DOOM".to_owned()], title.to_owned());
    let alert = "alert('a'); document.title = 'told'";
    let confirm = "document.title = `${confirm('a')}`";
    let prompt = "document.title = `${prompt('a', 'save-1')}`";
    assert_eq!(page(alert, accept).await, once("told"));
    assert_eq!(page(confirm, accept).await, once("true"));
    assert_eq!(page(confirm, cancel).await, once("false"));
    assert_eq!(page(prompt, accept).await, once("save-1"));
    assert_eq!(page(prompt, cancel).await, once("null"));
}

#[tokio::test]
async fn a_page_that_asks_for_ever_is_shown_three_times() {
    let accept = |dialogs: &Dialogs| press(ResponseType::Accept, dialogs);
    let shown = vec!["DOOM".to_owned(); 3];
    assert_eq!(
        page(ASKS_TEN_TIMES, accept).await,
        (shown, "over".to_owned())
    );
}

#[tokio::test]
async fn a_page_whose_window_goes_is_answered_no() {
    for script in [
        "document.title = `${confirm('a')}`",
        "document.title = `${prompt('a', 'save-1') !== null}`",
    ] {
        let (_, title) = page(script, Dialogs::end).await;
        assert_eq!(title, "false", "{script}");
    }
}
