use gpui::{App, Window};
use quiver_ui::{tell_in_alert, AlertSight};

use super::own_window::OwnWindow;
use super::OwnWindows;

impl OwnWindows {
    pub(super) fn not_saved(
        arrow: &str,
        name: String,
        cx: &mut App,
    ) {
        let Some(own) = cx.global_mut::<Self>().open.get_mut(arrow) else {
            return tell_in_main(&name, cx);
        };
        let window = own.window;
        let is_telling = own.unsaved.told_now().is_some();
        own.unsaved.add(name.clone());
        if is_telling {
            return;
        }
        let shown = window.update(cx, |_, window, cx| Self::tell_next(arrow, window, cx));
        if shown.is_err() {
            Self::was_told(arrow, cx);
            tell_in_main(&name, cx);
        }
    }

    pub(super) fn take(
        arrow: &str,
        cx: &mut App,
    ) -> Option<OwnWindow> {
        let mut own = cx.global_mut::<Self>().open.remove(arrow)?;
        drop(own.notice.take());
        for name in own.unsaved.untold() {
            tell_in_main(name, cx);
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
        let Some(name) = own.and_then(|own| own.unsaved.told_now()) else {
            return;
        };
        let (name, notice_of) = (name.to_owned(), own_windows.deps.not_saved_notice.clone());
        let notice = notice_of(&name, cx);
        let told = arrow.to_owned();
        let on_sight = move |sight, window: &mut Window, cx: &mut App| {
            Self::was_told(&told, cx);
            if sight == AlertSight::NotShown {
                tell_in_main(&name, cx);
            }
            Self::tell_next(&told, window, cx);
        };
        let open = tell_in_alert(notice, on_sight, window, cx);
        if let Some(own) = cx.global_mut::<Self>().open.get_mut(arrow) {
            own.notice = Some(open);
        }
    }

    fn was_told(
        arrow: &str,
        cx: &mut App,
    ) {
        if let Some(own) = cx.global_mut::<Self>().open.get_mut(arrow) {
            own.notice = None;
            own.unsaved.take_told();
        }
    }
}

fn tell_in_main(
    name: &str,
    cx: &mut App,
) {
    let tell = cx.global::<OwnWindows>().deps.not_saved.clone();
    tell(name, cx);
}
