use gpui::{App, InteractiveElement, MouseButton, Window};

pub trait AsksForMenu: InteractiveElement + Sized {
    #[cfg(target_os = "macos")]
    fn on_menu(
        self,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            open(window, cx);
        })
    }

    #[cfg(not(target_os = "macos"))]
    fn on_menu(
        self,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_up(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            open(window, cx);
        })
    }
}

impl<T: InteractiveElement> AsksForMenu for T {}
