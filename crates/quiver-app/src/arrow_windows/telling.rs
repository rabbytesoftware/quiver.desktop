use gpui::{App, Window};
use quiver_ui::{tell_in_alert, AlertSight};

use super::own_window::OwnWindow;
use super::unsaved_file::UnsavedFile;
use super::OwnWindows;

impl OwnWindows {
    pub(super) fn not_saved(
        arrow: &str,
        name: Option<String>,
        cx: &mut App,
    ) {
        let line_of = cx.global::<Self>().deps.not_saved_line.clone();
        let line = line_of(name.as_deref(), cx);
        let Some(own) = cx.global_mut::<Self>().open.get_mut(arrow) else {
            return tell_in_main(&line, cx);
        };
        let window = own.window;
        let is_telling = own.unsaved.told_now().is_some();
        own.unsaved.add(UnsavedFile {
            name,
            line: line.clone(),
        });
        if is_telling {
            return;
        }
        let shown = window.update(cx, |_, window, cx| Self::tell_next(arrow, window, cx));
        if shown.is_err() {
            Self::was_told(arrow, cx);
            tell_in_main(&line, cx);
        }
    }

    pub(super) fn take(
        arrow: &str,
        cx: &mut App,
    ) -> Option<OwnWindow> {
        let own = cx.global_mut::<Self>().open.remove(arrow)?;
        for line in own.unsaved.untold() {
            tell_in_main(line, cx);
        }
        Some(own)
    }

    fn tell_next(
        arrow: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        let own_windows = cx.global::<Self>();
        let own = own_windows.open.get(arrow);
        let Some(line) = own.and_then(|own| own.unsaved.told_now()) else {
            return;
        };
        let (line, notice_of) = (line.to_owned(), own_windows.deps.not_saved_notice.clone());
        let notice = notice_of(&line, cx);
        let told = arrow.to_owned();
        let on_sight = move |sight, window: &mut Window, cx: &mut App| {
            if !Self::is_open_in(&told, window, cx) {
                return;
            }
            Self::was_told(&told, cx);
            if sight == AlertSight::NotShown {
                tell_in_main(&line, cx);
            }
            Self::tell_next(&told, window, cx);
        };
        tell_in_alert(notice, on_sight, window, cx);
    }

    fn is_open_in(
        arrow: &str,
        window: &Window,
        cx: &App,
    ) -> bool {
        let own = cx.global::<Self>().open.get(arrow);
        own.is_some_and(|own| own.window == window.window_handle())
    }

    fn was_told(
        arrow: &str,
        cx: &mut App,
    ) {
        if let Some(own) = cx.global_mut::<Self>().open.get_mut(arrow) {
            own.unsaved.take_told();
        }
    }
}

fn tell_in_main(
    line: &str,
    cx: &mut App,
) {
    let tell = cx.global::<OwnWindows>().deps.not_saved.clone();
    tell(line, cx);
}
