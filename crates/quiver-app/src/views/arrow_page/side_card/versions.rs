use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, Context, Div};
use quiver_platform::clock::offset_ms;
use quiver_state::arrow_details::page::SideCard;
use quiver_state::console::build_info::BuildDescriptor;
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Palette, SelectLook};

use super::{mono, picker_row, row, section, section_of_rows};
use crate::model::{desktop_build, AppModel};
use crate::views::arrow_page::versions::VersionPickers;
use crate::views::arrow_page::ArrowPageView;

const PLACE: &str = "arrow.version";
const OWN: &str = "arrow.own-versions";

pub(super) fn pickers(
    view: &ArrowPageView,
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &mut Context<ArrowPageView>,
) -> Option<Div> {
    if !side.has_version_pickers {
        return None;
    }
    let heading = section(text::VERSION, tr, cx);
    let arrow = view.arrow.clone();
    let shown = view.arrow.read(cx);
    let pickers = VersionPickers {
        place: PLACE,
        look: SelectLook::Version,
        picked: shown.picked(),
        on_pick: Rc::new(move |picker, value, _, cx| {
            arrow.update(cx, |arrow, cx| {
                arrow.pick(|picked| picker.change(picked, value), cx);
            });
        }),
    };
    let channel = picker_row(tr.t(text::CHANNEL), pickers.channel(tr));
    let version = pickers
        .version()
        .filter(|_| !side.only_channels)
        .map(|version| picker_row(tr.t(text::VERSION), version));
    let own = own_rows(view, side, tr, palette, cx);
    Some(heading.child(channel).children(version).children(own))
}

fn versions_of(app: &AppModel) -> (String, Option<String>) {
    let core = app
        .core_versions
        .read(|versions| versions.as_ref().map(BuildDescriptor::from));
    let core = core.map(|core| core.words(offset_ms));
    (desktop_build(&app.services).words(offset_ms), core)
}

fn own_rows(
    view: &ArrowPageView,
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &Context<ArrowPageView>,
) -> Option<Div> {
    if !side.has_own_versions {
        return None;
    }
    let (app, core) = versions_of(view.app.read(cx));
    let spoken = match &core {
        Some(core) => format!("core {core}; app {app}"),
        None => format!("app {app}"),
    };
    let core = core.map(|core| row(tr.t(text::CORE), mono(core, palette)));
    let shown = div()
        .relative()
        .child(row(tr.t(text::APP), mono(app, palette)))
        .children(core)
        .child(probe(OWN, Kind::Text, tr.t(text::VERSION), true, spoken));
    Some(shown)
}

pub(super) fn own(
    view: &ArrowPageView,
    side: &SideCard,
    tr: &Translator,
    palette: &Palette,
    cx: &Context<ArrowPageView>,
) -> Option<Div> {
    if side.has_version_pickers {
        return None;
    }
    let rows = own_rows(view, side, tr, palette, cx)?;
    Some(section_of_rows(text::VERSION, tr, cx).child(rows))
}
