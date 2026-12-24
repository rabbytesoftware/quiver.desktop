use gpui::Context;
use quiver_state::console::build_info::{
    describe_core, describe_desktop, format_build, DesktopStamp, FormatOptions,
};
use quiver_state::i18n::en::sidebar as keys;
use quiver_ui::BuildReadout;

use super::super::Sidebar;
use crate::model::{build_indicator, AppModel};

const BUILDS: &str = "sidebar.build";
const CORE: &str = "core";
const APP: &str = "app";

pub(super) fn readout(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Option<BuildReadout> {
    let model = sidebar.app.read(cx);
    if !build_indicator(model).shown() {
        return None;
    }
    let readout = BuildReadout::new(BUILDS, model.t(keys::CONSOLE));
    let readout = match core_build(model) {
        Some(core) => readout.line(CORE, core),
        None => readout,
    };
    let app = sidebar.app.clone();
    let readout = readout
        .line(APP, app_build(model))
        .on_click(move |_, _, cx| {
            app.update(cx, |model, cx| {
                model.set_console_open(!model.console_open, cx);
            });
        });
    Some(readout)
}

fn core_build(model: &AppModel) -> Option<String> {
    let build = model
        .core_versions
        .read(|core| describe_core(core.as_ref()))?;
    Some(format_build(&build, FormatOptions::default()))
}

fn app_build(model: &AppModel) -> String {
    let info = model.services.release.build_info();
    let build = describe_desktop(&DesktopStamp {
        channel: info.channel.clone(),
        label: info.stamp.label.clone(),
        commit: info.stamp.commit.clone(),
        built_at: info.stamp.built_at.and_then(|at| i64::try_from(at).ok()),
    });
    format_build(&build, FormatOptions::default())
}
