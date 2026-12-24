use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, AnyView, App, Bounds, Pixels, SharedString, Window};

use crate::surfaces::tooltips::tooltip_popup::TooltipPopup;

type Anchor = Rc<Cell<Option<Bounds<Pixels>>>>;

pub struct Tip {
    text: SharedString,
    anchor: Anchor,
}

pub fn tooltip(text: impl Into<SharedString>) -> Tip {
    Tip {
        text: text.into(),
        anchor: Rc::default(),
    }
}

impl Tip {
    pub(crate) fn probe(&self) -> impl IntoElement {
        let anchor = self.anchor.clone();
        canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    pub(crate) fn builder(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let Tip { text, anchor } = self;
        move |_, cx| {
            let anchor = anchor.get();
            let text = text.clone();
            cx.new(|_| TooltipPopup { text, anchor }).into()
        }
    }
}
