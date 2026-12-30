use std::rc::Rc;

use gpui::{App, Global, Window};

pub struct PointerWatch(Rc<dyn Fn(&Window) -> bool>);

impl Global for PointerWatch {}

impl PointerWatch {
    pub fn install(
        cx: &mut App,
        is_inside: impl Fn(&Window) -> bool + 'static,
    ) {
        cx.set_global(Self(Rc::new(is_inside)));
    }

    pub(super) fn has_seen_it_leave(
        window: &Window,
        cx: &App,
    ) -> bool {
        let watch = cx.try_global::<Self>();
        watch.is_some_and(|watch| !(watch.0)(window))
    }
}
