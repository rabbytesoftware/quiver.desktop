use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, AnyView, App, SharedString, Window};

use crate::surfaces::tooltips::tip_place::TipPlace;
use crate::surfaces::tooltips::tooltip_popup::TooltipPopup;

pub struct Tip {
    text: SharedString,
    place: Rc<RefCell<TipPlace>>,
    has_opened: bool,
}

pub fn tooltip(text: impl Into<SharedString>) -> Tip {
    Tip {
        text: text.into(),
        place: Rc::default(),
        has_opened: false,
    }
}

impl Tip {
    pub fn not_while_open(
        mut self,
        has_opened: bool,
    ) -> Self {
        self.has_opened = has_opened;
        self
    }

    pub(crate) fn end(&self) -> impl Fn(&mut Window) + 'static {
        let place = self.place.clone();
        move |window| {
            place.borrow().end_until_the_pointer_left();
            window.refresh();
        }
    }

    pub(crate) fn probe(&self) -> impl IntoElement {
        let (place, has_opened) = (self.place.clone(), self.has_opened);
        canvas(
            move |bounds, window, _| {
                let kept = TipPlace::kept(window);
                kept.move_to(bounds, window);
                if has_opened {
                    kept.end_until_the_pointer_left();
                }
                place.replace(kept.clone());
                kept
            },
            |_, kept, window, _| kept.begin_again_once_the_pointer_left(window),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    pub(crate) fn builder(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let Tip { text, place, .. } = self;
        move |_, cx| {
            let place = place.borrow().clone();
            let text = text.clone();
            cx.new(|_| TooltipPopup { text, place }).into()
        }
    }
}
