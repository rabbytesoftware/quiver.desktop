use gpui::{
    point, px, App, BoxShadow, ElementId, FocusHandle, Hsla, InteractiveElement, SharedString,
    Window,
};

pub fn keyed_focus(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let key = ElementId::from((id.clone(), "focus"));
    window
        .use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

pub(crate) fn focus_of_meaning(
    id: &ElementId,
    meaning: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let id = ElementId::from((id.clone(), meaning.clone()));
    keyed_focus(&id, window, cx)
}

pub trait FocusableExt: InteractiveElement + Sized {
    fn no_pointer_focus(self) -> Self {
        self.on_any_mouse_down(|_, window, _| window.prevent_default())
    }
}

impl<T: InteractiveElement + Sized> FocusableExt for T {}

fn spread(
    color: Hsla,
    px_: f32,
) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(px_),
    }
}

pub fn ring(
    color: Hsla,
    width: f32,
) -> BoxShadow {
    spread(color, width)
}
