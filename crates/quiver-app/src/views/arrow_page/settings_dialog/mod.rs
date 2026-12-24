mod dependencies;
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
use quiver_state::arrow_details::settings_dialog::{
    settings_sections, DependencyLine, ExtensionLine, Management, SettingsSection,
};
use quiver_state::domain::{ArrowDetail, Usage};
use quiver_state::i18n::Translator;
use quiver_state::queries::usage::fetch_usage;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Dialog, Palette, ScrollArea};

use self::general::GeneralFacts;
use self::variables::VariablesSection;
use self::version::VersionSection;
use super::dialog_header::dialog_header;
use super::shown_arrow::ShownArrow;
use crate::bridge::{follow_store, spawn_action};
use crate::model::AppModel;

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
    usage: Option<Usage>,
    variables: Entity<VariablesSection>,
    version: Entity<VersionSection>,
    _following: [Subscription; 4],
}

pub fn open(
    arrow: &Entity<ShownArrow>,
    section: SettingsSection,
    cx: &mut App,
) {
    let app = arrow.read(cx).app().clone();
    let dialog = cx.new(|cx| SettingsDialog::new(arrow.clone(), section, cx));
    app.update(cx, |model, cx| {
        model.open_modal(SETTINGS, dialog.into(), cx)
    });
}

pub fn close(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    app.update(cx, |model, cx| model.close_modal(SETTINGS, cx));
}

impl SettingsDialog {
    fn new(
        arrow: Entity<ShownArrow>,
        asked: SettingsSection,
        cx: &mut Context<Self>,
    ) -> Self {
        let host = arrow.read(cx).app().read(cx).services.host.clone();
        follow_store(cx, host.store(), Self::close_on_another_host);
        let id = host.id();
        let variables = cx.new(|cx| VariablesSection::new(arrow.clone(), id.clone(), cx));
        let version = cx.new(|cx| VersionSection::new(arrow.clone(), id.clone(), cx));
        let banner = arrow.read(cx).banner().clone();
        let following = [
            cx.observe(&banner, |_, _, cx| cx.notify()),
            cx.observe(&arrow, |_, _, cx| cx.notify()),
            cx.observe(&variables, |_, _, cx| cx.notify()),
            cx.observe(&version, |_, _, cx| cx.notify()),
        ];
        let dialog = Self {
            arrow,
            host: id,
            asked,
            usage: None,
            variables,
            version,
            _following: following,
        };
        dialog.measure(cx);
        dialog
    }

    fn close_on_another_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let app = self.arrow.read(cx).app().clone();
        if app.read(cx).services.host.id() != self.host {
            close(&app, cx);
        }
    }

    fn measure(
        &self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        let model = arrow.app().read(cx);
        let services = &model.services;
        let Some(detail) = arrow.detail() else {
            return;
        };
        if !services.host.supports(NewRoute::Usage) {
            return;
        }
        let (api, host) = (services.api.clone(), services.host.clone());
        let namespace = detail.namespace.clone();
        let handle = model.handle().clone();
        let work = async move { fetch_usage(api.as_ref(), &host, &namespace).await };
        spawn_action(cx, &handle, work, |dialog, read, cx| {
            dialog.usage = read
                .inspect_err(|err| log::warn!("the size of an arrow could not be read: {err}"))
                .unwrap_or_default();
            cx.notify();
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

    fn general_section(
        &self,
        detail: &ArrowDetail,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let arrow = self.arrow.read(cx);
        let services = &arrow.app().read(cx).services;
        let job = arrow.job(cx);
        let facts = GeneralFacts {
            detail,
            usage: self.usage.as_ref(),
            management: Management::of(detail, job.as_ref(), &services.arrows.entries()),
            has_allowed: services.saved.has_allowed(&self.host, &detail.namespace),
        };
        self.general(&facts, tr, palette, cx)
    }

    fn body(
        &self,
        detail: &ArrowDetail,
        shown: SettingsSection,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let entries = || {
            let model = self.arrow.read(cx).app().read(cx);
            model.services.arrows.entries()
        };
        match shown {
            SettingsSection::General => self.general_section(detail, tr, palette, cx),
            SettingsSection::Variables => div().child(self.variables.clone()),
            SettingsSection::Version => div().child(self.version.clone()),
            SettingsSection::Extensions => {
                let lines = ExtensionLine::all_of(&entries(), &detail.namespace);
                let title = shown.title(&detail.accepts, tr);
                self.extensions(title, &lines, tr, palette, cx)
            }
            SettingsSection::Dependencies => {
                let entries = entries();
                dependencies::dependencies(
                    &DependencyLine::used_by(detail, &entries),
                    &DependencyLine::depends_on(detail, &entries),
                    tr,
                    palette,
                )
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
        let (app, detail) = (arrow.app().clone(), arrow.detail().cloned());
        let model = app.read(cx);
        let tr = model.translator;
        let Some(detail) = detail else {
            return Dialog::new(SETTINGS);
        };
        let sections = settings_sections(&detail, &model.services.arrows.entries());
        let shown = sections.iter().find(|section| **section == self.asked);
        let Some(shown) = shown.or(sections.first()).copied() else {
            return Dialog::new(SETTINGS);
        };
        let navigation = self.navigation(&detail, &sections, shown, &tr, &palette, cx);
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
            .width(WIDTH)
            .h(px(HEIGHT))
            .show_close(false)
            .on_dismiss(move |_, cx| close(&app, cx))
            .children(header)
            .child(columns)
            .children(self.footer(shown, &tr, cx))
            .child(probe(SETTINGS, Kind::Dialog, detail.name, true, ""))
    }
}

#[cfg(test)]
mod tests;
