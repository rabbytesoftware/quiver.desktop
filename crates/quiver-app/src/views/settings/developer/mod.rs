mod arrows;
mod builds;
mod demo_rows;
mod options;
#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, Context, Div, Window};

use super::engine::waiting;
use super::SettingsView;

pub(super) fn developer(
    view: &SettingsView,
    window: &Window,
    cx: &Context<SettingsView>,
) -> Div {
    let sections = div()
        .children(demo_rows::demo(view, cx))
        .child(builds::builds(view, cx))
        .child(builds::own_arrows(view, cx));
    let core = view.core.read(cx);
    let Some(model) = &core.model else {
        return sections.child(waiting(view, cx));
    };
    sections
        .child(arrows::arrows(view, &model.auto_register, cx))
        .children(options::options(view, &core.options, window, cx))
}
