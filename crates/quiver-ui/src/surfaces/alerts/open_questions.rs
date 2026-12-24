use std::collections::HashMap;

use gpui::{App, Global, WindowId};

use crate::surfaces::alerts::open_alert::OpenAlert;

#[derive(Default)]
struct OpenQuestions(HashMap<WindowId, OpenAlert>);

impl Global for OpenQuestions {}

pub(super) fn has_a_question(
    window: WindowId,
    cx: &App,
) -> bool {
    cx.try_global::<OpenQuestions>()
        .is_some_and(|open| open.0.contains_key(&window))
}

pub(super) fn keep_question(
    window: WindowId,
    question: OpenAlert,
    cx: &mut App,
) {
    cx.default_global::<OpenQuestions>()
        .0
        .insert(window, question);
}

pub fn end_question(
    window: WindowId,
    cx: &mut App,
) {
    drop(cx.default_global::<OpenQuestions>().0.remove(&window));
}
