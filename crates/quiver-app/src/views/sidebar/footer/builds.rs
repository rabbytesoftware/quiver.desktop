use gpui::Context;
use quiver_platform::clock::offset_ms;
use quiver_state::console::build_info::BuildDescriptor;
use quiver_state::i18n::en::sidebar as keys;
use quiver_ui::BuildReadout;

use super::super::Sidebar;
use crate::model::{build_indicator, desktop_build, AppModel};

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
    let readout = BuildReadout::new(BUILDS, model.t(keys::CONSOLE)).still(sidebar.is_resting(cx));
    let core = model
        .core_versions
        .read(|core| core.as_ref().map(BuildDescriptor::from));
    let readout = match core {
        Some(core) => readout.line(CORE, core.words(offset_ms)),
        None => readout,
    };
    let app = sidebar.app.clone();
    let desktop = desktop_build(&model.services).words(offset_ms);
    let readout = readout
        .line(APP, desktop)
        .on_click(move |_, _, cx| app.update(cx, AppModel::toggle_console));
    Some(readout)
}
