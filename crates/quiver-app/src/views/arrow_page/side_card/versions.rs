use std::rc::Rc;

use gpui::prelude::*;
use gpui::{Context, Div};
use quiver_state::arrow_details::page::SideCard;
use quiver_state::console::build_info::{
    describe_core, describe_desktop, format_build, DesktopStamp, FormatOptions,
};
use quiver_state::i18n::en::arrow_page::page as text;
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Palette, SelectLook};

use super::{mono, row, section};
use crate::model::AppModel;
use crate::views::arrow_page::versions::VersionPickers;
use crate::views::arrow_page::ArrowPageView;

const PLACE: &str = "arrow.version";
const OWN: &str = "arrow.own-versions";

pub(super) fn pickers(
    view: &ArrowPageView,
    side: &SideCard,
    tr: &Translator,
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
    let channel = row(tr.t(text::CHANNEL), pickers.channel(tr));
    let version = pickers
        .version()
        .map(|version| row(tr.t(text::VERSION), version));
    Some(heading.child(channel).children(version))
}

fn versions_of(app: &AppModel) -> (String, Option<String>) {
    let info = app.services.release.build_info();
    let options = FormatOptions::default();
    let desktop = describe_desktop(&DesktopStamp {
        channel: info.channel.clone(),
        label: info.stamp.label.clone(),
        commit: info.stamp.commit.clone(),
        built_at: info
            .stamp
            .built_at
            .and_then(|seconds| i64::try_from(seconds).ok()),
    });
    let core = app
        .core_versions
        .read(|versions| describe_core(versions.as_ref()));
    let core = core.map(|core| format_build(&core, options));
    (format_build(&desktop, options), core)
}

pub(super) fn own(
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
    let shown = section(text::VERSION, tr, cx)
        .relative()
        .child(row(tr.t(text::APP), mono(app, palette)))
        .children(core)
        .child(probe(OWN, Kind::Text, tr.t(text::VERSION), true, spoken));
    Some(shown)
}
