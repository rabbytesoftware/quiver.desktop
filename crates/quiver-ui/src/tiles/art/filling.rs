use gpui::prelude::*;
use gpui::{div, Div};

pub(crate) fn filling() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden()
}
