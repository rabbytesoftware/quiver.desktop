use gpui::{App, Global, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub struct Win32Windows(fn(&Window) -> Option<isize>);

impl Global for Win32Windows {}

impl Win32Windows {
    pub fn install(cx: &mut App) {
        cx.set_global(Self(handle_of));
    }

    pub fn of(
        window: &Window,
        cx: &App,
    ) -> Option<isize> {
        let windows = cx.try_global::<Self>()?;
        (windows.0)(window)
    }
}

fn handle_of(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Empty, TestAppContext};

    use super::*;

    const HANDLE: isize = 7;

    #[gpui::test]
    fn a_window_has_a_handle_only_where_the_system_is_asked_for_it(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Empty);
        let handle = |cx: &mut TestAppContext| {
            window
                .update(cx, |_, window, cx| Win32Windows::of(window, cx))
                .unwrap()
        };
        assert_eq!(handle(cx), None);
        cx.update(|cx| cx.set_global(Win32Windows(|_| Some(HANDLE))));
        assert_eq!(handle(cx), Some(HANDLE));
    }
}
