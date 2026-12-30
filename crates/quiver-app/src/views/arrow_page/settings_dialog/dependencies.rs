use gpui::prelude::*;
use gpui::{div, Div};
use quiver_state::arrow_details::settings_dialog::DependencyLine;
use quiver_state::i18n::en::arrow_page::arrow_settings as keys;
use quiver_state::i18n::Translator;
use quiver_ui::Palette;

use super::rows::{arrow_row, first_heading, mono_value, next_heading};
use crate::views::arrow_page::icon::icon_of;
use crate::views::hosted::hosted;

fn row(
    line: &DependencyLine,
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let kind = line
        .kind
        .map(|kind| mono_value(tr.t(kind), palette).into_any_element());
    arrow_row(
        icon_of(&line.name, &line.namespace, line.icon.as_ref()),
        line.name.clone().into(),
        hosted(&line.namespace),
        kind.into_iter().collect(),
        palette,
    )
}

pub(super) fn dependencies(
    used_by: &[DependencyLine],
    depends_on: &[DependencyLine],
    tr: &Translator,
    palette: &Palette,
) -> Div {
    let rows = |lines: &[DependencyLine]| -> Vec<Div> {
        lines.iter().map(|line| row(line, tr, palette)).collect()
    };
    let needed = match used_by.is_empty() {
        true => first_heading(tr.t(keys::DEPENDS_ON), palette),
        false => next_heading(tr.t(keys::DEPENDS_ON), palette),
    };
    div()
        .when(!used_by.is_empty(), |body| {
            body.child(first_heading(tr.t(keys::USED_BY), palette))
        })
        .children(rows(used_by))
        .when(!depends_on.is_empty(), |body| body.child(needed))
        .children(rows(depends_on))
}
