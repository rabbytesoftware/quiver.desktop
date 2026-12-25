use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, AnyView, App, SharedString, Window};

use crate::surfaces::tooltips::tip_place::TipPlace;
use crate::surfaces::tooltips::tooltip_popup::TooltipPopup;

pub struct Tip {
    text: SharedString,
    place: Rc<RefCell<TipPlace>>,
}

pub fn tooltip(text: impl Into<SharedString>) -> Tip {
    Tip {
        text: text.into(),
        place: Rc::default(),
    }
}

impl Tip {
    pub(crate) fn probe(&self) -> impl IntoElement {
        let place = self.place.clone();
        canvas(
            move |bounds, window, _| {
                let kept = TipPlace::kept(window);
                kept.move_to(bounds, window);
                place.replace(kept);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    pub(crate) fn builder(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let Tip { text, place } = self;
        move |_, cx| {
            let place = place.borrow().clone();
            let text = text.clone();
            cx.new(|_| TooltipPopup { text, place }).into()
        }
    }
}
