use std::sync::Arc;

use gpui::{AnyWindowHandle, App, AppContext as _, Global};
use quiver_platform::window::MAIN_WINDOW;
use quiver_platform::DialogWords;
use quiver_state::i18n::en::arrowapp;
use quiver_state::i18n::Translator;
use quiver_theme::gradient::Backing;
use quiver_theme::Tokens;
use quiver_ui::{install, QuiverTheme};

use super::closing::quitting::LONGEST_WAIT_FOR_PAGES;
use super::closing::{close_all_but, forget_closed, quitting, remember_all};
use super::{open_window, page_look, quit_soon, Behind, WindowMemory, WindowPlan, MAIN_HEADER};
use crate::model::app_model;
use crate::services::{termination, AppServices, EmbeddedPages};
use crate::shell::{system_mode, AppShell};

struct MainWindow(AnyWindowHandle);

impl Global for MainWindow {}

pub fn open_main_window(
    cx: &mut App,
    backing: Backing,
) -> Option<AnyWindowHandle> {
    let app = app_model(cx);
    let system = system_mode(app.read(cx), cx.window_appearance());
    let mode = app.read(cx).theme.choice.light_or_dark(system);
    install(cx, mode, backing, &Tokens::neutral(mode, backing));
    let services = app.read(cx).services.clone();
    if let Some(pages) = services.pages.clone() {
        dress(pages, cx);
    }
    let plan = WindowPlan {
        spec: &MAIN_WINDOW,
        title: MAIN_WINDOW.title.to_owned(),
        header: MAIN_HEADER,
        memory: WindowMemory::of_main(services.key_value.clone()),
        backing,
        pages: services.pages.clone(),
        on_comeback: services.on_comeback(),
    };
    let opened = open_window(
        plan,
        cx,
        |_, cx| {
            close_the_others(cx);
            None
        },
        |window, cx| cx.new(|cx| AppShell::new(app, window, cx)),
    );
    let main = match opened {
        Ok(main) => main,
        Err(error) => {
            log::error!("could not open the main window: {error}");
            cx.quit();
            return None;
        }
    };
    cx.set_global(MainWindow(main));
    look_behind(main, cx);
    end_with(main, services, cx);
    Some(main)
}

fn look_behind(
    main: AnyWindowHandle,
    cx: &mut App,
) {
    let looked = main.update(cx, |_, window, cx| Behind::look_at(window, cx));
    if let Err(error) = looked {
        log::warn!("what paints the main window is not known: {error}");
    }
}

pub fn bring_main_forward(cx: &mut App) -> bool {
    let Some(&MainWindow(main)) = cx.try_global::<MainWindow>() else {
        return false;
    };
    main.update(cx, |_, window, _| window.activate_window())
        .is_ok()
}

fn dress(
    pages: Arc<EmbeddedPages>,
    cx: &mut App,
) {
    pages.word_dialogs(dialog_words(app_model(cx).read(cx).translator));
    pages.wear(page_look::look(cx));
    cx.observe_global::<QuiverTheme>(move |cx| pages.wear(page_look::look(cx)))
        .detach();
}

fn dialog_words(translator: Translator) -> DialogWords {
    DialogWords {
        agree: translator.t(arrowapp::DIALOG_AGREE),
        cancel: translator.t(arrowapp::DIALOG_CANCEL),
    }
}

fn end_with(
    main: AnyWindowHandle,
    services: Arc<AppServices>,
    cx: &mut App,
) {
    cx.on_window_closed(forget_closed).detach();
    quitting::prepare_dialogs_for_quitting();
    quitting::when_closed(main, cx, quit_soon);
    quitting::when_told(termination::asked_to_end(services.handle()), cx, quit_soon);
    clean_up_with(services, cx);
}

fn clean_up_with(
    services: Arc<AppServices>,
    cx: &App,
) {
    quitting::clean_up_first(cx, move |cx| {
        remember_all(cx);
        close_the_others(cx);
        services.shutdown();
        end_pages(&services);
    });
}

fn end_pages(services: &AppServices) {
    let Some(pages) = &services.pages else {
        return;
    };
    pages.end_all();
    if let Some(gone) = pages.all_gone_and_their_files_done() {
        quitting::wait_for_pages(gone, LONGEST_WAIT_FOR_PAGES, services.handle());
    }
}

fn close_the_others(cx: &mut App) {
    if let Some(&MainWindow(main)) = cx.try_global::<MainWindow>() {
        close_all_but(main, cx);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use gpui::{Empty, TestAppContext};
    use quiver_state::i18n::Locale;

    use super::*;
    use crate::demo::testing::demo_services;

    #[test]
    fn a_page_s_dialog_has_the_words_of_the_language_in_use() {
        let wanted = DialogWords {
            agree: "OK".to_owned(),
            cancel: "Cancel".to_owned(),
        };
        assert_eq!(dialog_words(Translator::new(Locale::En)), wanted);
    }

    #[gpui::test]
    fn the_main_window_comes_before_an_arrow_s(cx: &mut TestAppContext) {
        let main: AnyWindowHandle = cx.add_window(|_, _| Empty).into();
        let arrow: AnyWindowHandle = cx.add_window(|_, _| Empty).into();
        arrow
            .update(cx, |_, window, _| window.activate_window())
            .unwrap();
        assert!(!cx.update(bring_main_forward));
        assert!(cx.update(|cx| cx.active_window()) == Some(arrow));

        cx.update(|cx| cx.set_global(MainWindow(main)));
        assert!(cx.update(bring_main_forward));
        assert!(cx.update(|cx| cx.active_window()) == Some(main));

        main.update(cx, |_, window, _| window.remove_window())
            .unwrap();
        assert!(!cx.update(bring_main_forward));
    }

    #[gpui::test]
    async fn quiver_has_not_ended_before_the_files_of_its_pages_are_done(cx: &mut TestAppContext) {
        let (pages, inbox) = EmbeddedPages::with_files_done_by_hand();
        let mut services = demo_services(cx).await;
        Arc::get_mut(&mut services).unwrap().pages = Some(Arc::new(pages));
        cx.update(|cx| clean_up_with(services, cx));

        let seen = Arc::new(Mutex::new(Vec::new()));
        let done = seen.clone();
        let files = std::thread::spawn(move || {
            let somebody_waits = inbox.recv().unwrap();
            done.lock().unwrap().push("the files are done");
            somebody_waits();
        });
        cx.update(|cx| cx.shutdown());
        seen.lock().unwrap().push("Quiver ends");
        assert_eq!(*seen.lock().unwrap(), ["the files are done", "Quiver ends"]);
        files.join().unwrap();
    }
}
