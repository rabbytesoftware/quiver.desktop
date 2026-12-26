use std::rc::Rc;

use gpui::{App, ClickEvent, KeyDownEvent, MouseDownEvent, Window};

type DismissFn = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Default)]
pub(crate) struct Dismissal {
    act: Option<DismissFn>,
}

impl Dismissal {
    pub(crate) fn new(act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            act: Some(Rc::new(act)),
        }
    }

    pub(crate) fn on_escape(&self) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) {
        let dismissal = self.clone();
        move |event, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                dismissal.dismiss(window, cx);
            }
        }
    }

    pub(crate) fn on_press(&self) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) {
        let dismissal = self.clone();
        move |_, window, cx| dismissal.dismiss(window, cx)
    }

    pub(crate) fn on_click(&self) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
        let dismissal = self.clone();
        move |_, window, cx| dismissal.dismiss(window, cx)
    }

    fn dismiss(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(act) = &self.act {
            act(window, cx);
        }
    }
}
