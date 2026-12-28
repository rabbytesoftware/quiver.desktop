mod dependencies;
mod dependents;
mod extensions;
mod footer;
mod general;
mod navigation;
mod row_button;
mod rows;
mod variables;
mod version;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, IntoElement, Render, Subscription, Window};
use quiver_core_client::NewRoute;
use quiver_platform::clock::offset_ms;
use quiver_state::arrow_details::settings_dialog::{SettingsInput, SettingsModel, SettingsSection};
use quiver_state::domain::{ArrowDetail, Usage};
use quiver_state::i18n::Translator;
use quiver_state::queries::usage::fetch_usage;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Dialog, Palette, ScrollArea};
use std::rc::Rc;

use self::dependents::Dependents;
use self::variables::VariablesSection;
use self::version::VersionSection;
use super::dialog_header::dialog_header;
use super::shown_arrow::ShownArrow;
use crate::bridge::{follow_store, spawn_action};
use crate::model::AppModel;
use crate::views::removal::AskedRemoval;

pub const SETTINGS: &str = "arrow.settings";
const BODY: &str = "arrow.settings.body";
const CLOSE: &str = "arrow.settings.close";
const WIDTH: f32 = 820.0;
const ART_WIDTH: f32 = 240.0;
const HEIGHT: f32 = 540.0;
const BODY_PADDING_X: f32 = 28.0;
const BODY_ABOVE: f32 = 8.0;
const BODY_BELOW: f32 = 20.0;

pub struct SettingsDialog {
    arrow: Entity<ShownArrow>,
    host: String,
    asked: SettingsSection,
    asked_removals: Vec<AskedRemoval>,
    usage: Option<Usage>,
    dependents: Dependents,
    model: Rc<SettingsModel>,
    variables: Entity<VariablesSection>,
    version: Entity<VersionSection>,
    _following: [Subscription; 5],
}

pub fn open(
    arrow: &Entity<ShownArrow>,
    kept: &mut Option<Entity<SettingsDialog>>,
    section: SettingsSection,
    cx: &mut App,
) {
    let app = arrow.read(cx).app().clone();
    let host = app.read(cx).services.host.id();
    let still = kept.take().filter(|dialog| {
        let dialog = dialog.read(cx);
        dialog.host == host && !dialog.variables.read(cx).has_left(cx)
    });
    let dialog = still.unwrap_or_else(|| cx.new(|cx| SettingsDialog::new(arrow.clone(), host, cx)));
    dialog.update(cx, |dialog, cx| dialog.opened_at(section, cx));
    *kept = Some(dialog.clone());
    if dialog.read(cx).model.sections.is_empty() {
        return;
    }
    app.update(cx, |model, cx| {
        model.open_modal_of_this_host(SETTINGS, dialog.into(), cx)
    });
}

pub fn close(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    app.update(cx, |model, cx| model.close_modal(SETTINGS, cx));
}

fn is_open(
    app: &Entity<AppModel>,
    cx: &App,
) -> bool {
    app.read(cx).modals.is_open(SETTINGS)
}

impl SettingsDialog {
    fn new(
        arrow: Entity<ShownArrow>,
        host: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = arrow.read(cx).app().read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::read_again);
        follow_store(cx, services.downloads.store(), Self::read_again);
        follow_store(cx, services.starts.tries().store(), Self::read_again);
        follow_store(cx, services.saved.store(), Self::read_again);
        let variables = cx.new(|cx| VariablesSection::new(arrow.clone(), host.clone(), cx));
        let version = cx.new(|cx| VersionSection::new(arrow.clone(), host.clone(), cx));
        let banner = arrow.read(cx).banner().clone();
        let app = arrow.read(cx).app().clone();
        let following = [
            cx.observe(&app, |dialog, app, cx| {
                dialog.withdraw_once_closed(&app, cx)
            }),
            cx.observe(&banner, |_, _, cx| cx.notify()),
            cx.observe(&arrow, |dialog, _, cx| dialog.follow_the_arrow(cx)),
            cx.observe(&variables, |_, _, cx| cx.notify()),
            cx.observe(&version, |_, _, cx| cx.notify()),
        ];
        Self {
            arrow,
            host,
            asked: SettingsSection::General,
            asked_removals: Vec::new(),
            usage: None,
            dependents: Dependents::default(),
            model: Rc::default(),
            variables,
            version,
            _following: following,
        }
    }

    fn opened_at(
        &mut self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) {
        self.asked = section;
        self.variables
            .update(cx, |variables, cx| variables.hide_secrets(cx));
        self.dependents.ask_again();
        self.read_dependents(cx);
        self.read_again(cx);
        self.measure(cx);
        cx.notify();
    }

    fn model_of(
        &self,
        cx: &App,
    ) -> SettingsModel {
        let arrow = self.arrow.read(cx);
        let model = arrow.app().read(cx);
        let services = &model.services;
        let Some(detail) = arrow.detail() else {
            return SettingsModel::default();
        };
        let row = services.arrows.row_of_card(&detail.namespace);
        let listed = row.as_ref().map_or(&detail.namespace, |row| &row.namespace);
        let removals = services.arrows.removals_under_way();
        let input = SettingsInput {
            host: &self.host,
            platform: &services.host.platform_of(&self.host).unwrap_or_default(),
            detail,
            fresh_usage: self.usage.as_ref(),
            entries: &services.arrows.entries(),
            downloads: &services.downloads.of(&self.host),
            tries: services.starts.tries(),
            dependents: self.dependents.read(),
            is_leaving: removals.contains_key(listed),
            removals: &removals,
            has_allowed: services.saved.has_allowed(&self.host, &detail.namespace),
            offset_ms,
        };
        SettingsModel::of(&input, &model.translator)
    }

    fn follow_the_arrow(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.read_again(cx);
        cx.notify();
    }

    fn read_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.forget_what_is_gone(cx);
        let is_open = is_open(self.arrow.read(cx).app(), cx);
        if is_open {
            self.read_dependents(cx);
        }
        let model = self.model_of(cx);
        let has_left = self.variables.read(cx).has_left(cx);
        if has_left || (is_open && model.sections.is_empty()) {
            self.leave(cx);
        }
        if model != *self.model {
            self.model = Rc::new(model);
            cx.notify();
        }
    }

    fn forget_what_is_gone(
        &mut self,
        cx: &App,
    ) {
        let detail = self.arrow.read(cx).detail();
        if detail.is_some_and(|detail| !detail.state.is_installed()) {
            self.usage = None;
        }
    }

    fn withdraw_once_closed(
        &mut self,
        app: &Entity<AppModel>,
        cx: &mut Context<Self>,
    ) {
        if is_open(app, cx) {
            return;
        }
        for asked in self.asked_removals.drain(..) {
            asked.withdraw(app, cx);
        }
    }

    fn leave(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let app = self.arrow.read(cx).app().clone();
        self.variables
            .update(cx, |variables, cx| variables.cancel(cx));
        close(&app, cx);
    }

    fn measure(
        &self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let model = arrow.app().read(cx);
        let services = &model.services;
        let detail = arrow.detail();
        let Some(detail) = detail.filter(|detail| detail.state.is_installed()) else {
            return;
        };
        if !services.host.supports(NewRoute::Usage) {
            return;
        }
        let (api, host) = (services.api.clone(), services.host.clone());
        let namespace = detail.namespace.clone();
        let handle = model.handle().clone();
        let work = async move { fetch_usage(api.as_ref(), &host, &namespace).await };
        spawn_action(cx, &handle, work, |dialog, read, cx| match read {
            Ok(usage) => {
                dialog.usage = usage;
                dialog.read_again(cx);
            }
            Err(err) => log::warn!(
                "the size of an arrow could not be read: {}",
                err.without_what_core_said()
            ),
        });
    }

    fn turn_to(
        &mut self,
        section: SettingsSection,
        cx: &mut Context<Self>,
    ) {
        self.asked = section;
        cx.notify();
    }

    fn body(
        &self,
        detail: &ArrowDetail,
        shown: SettingsSection,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let model = &self.model;
        match shown {
            SettingsSection::General => self.general(&detail.name, tr, palette, cx),
            SettingsSection::Variables => div().child(self.variables.clone()),
            SettingsSection::Version => div().child(self.version.clone()),
            SettingsSection::Extensions => {
                let title = shown.title(&detail.accepts, tr);
                self.extensions(title, &model.extensions, tr, palette, cx)
            }
            SettingsSection::Dependencies => {
                dependencies::dependencies(&model.used_by, &model.depends_on, tr, palette)
            }
        }
    }
}

impl Render for SettingsDialog {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let arrow = self.arrow.read(cx);
        let (app, whole) = (arrow.app().clone(), arrow.whole());
        let tr = app.read(cx).translator;
        let Some(((detail, _), shown)) = whole.zip(self.model.shown(self.asked)) else {
            return Dialog::new(SETTINGS);
        };
        let sections = &self.model.sections;
        let navigation = self.navigation(&detail, sections, shown, &tr, cx);
        let body = self
            .body(&detail, shown, &tr, &palette, cx)
            .px(px(BODY_PADDING_X))
            .pt(px(BODY_ABOVE))
            .pb(px(BODY_BELOW));
        let columns = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(navigation)
            .child(ScrollArea::new(BODY).child(body));
        let header = dialog_header(CLOSE, ART_WIDTH, &self.arrow, close, cx);
        Dialog::new(SETTINGS)
            .open(true)
            .at_once()
            .width(WIDTH)
            .h(px(HEIGHT))
            .show_close(false)
            .on_dismiss(move |_, cx| close(&app, cx))
            .children(header)
            .child(columns)
            .children(self.footer(shown, &tr, cx))
            .child(probe(SETTINGS, Kind::Dialog, detail.name.clone(), true, ""))
    }
}

#[cfg(test)]
mod leaving_tests;
#[cfg(test)]
mod places;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
