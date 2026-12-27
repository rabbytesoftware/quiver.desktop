mod appearance;
mod core;
mod developer;
mod engine;
mod general;
mod navigation;
mod part_updates;
pub(in crate::views) mod rows;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod typed_fields;

use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, Div, Entity, Render, Subscription, Window};
use quiver_state::i18n::en::settings as keys;
use quiver_state::settings::SettingsTab;
use quiver_ui::{KeepsPlace, PageHeader, ThemePicker};

use self::core::CoreSettings;
use self::navigation::Navigation;
use self::typed_fields::TypedFields;
use crate::bridge::{follow_store, observe_store};
use crate::model::AppModel;
use crate::views::grid_page::{content_width, page};
use crate::views::remote::RemoteView;

const BODY: &str = "settings.body";
const SCREEN: &str = "settings";
const BELOW_THE_TITLE: f32 = 22.0;
const RAIL: f32 = 190.0;
const GAP: f32 = 32.0;
const STACKED_GAP: f32 = 22.0;
const STACKED_UP_TO: f32 = 600.0;
const BODY_WIDEST: f32 = 760.0;
const WIDEST: f32 = RAIL + GAP + BODY_WIDEST;

pub struct SettingsView {
    app: Entity<AppModel>,
    core: Entity<CoreSettings>,
    remote: Entity<RemoteView>,
    navigation: Navigation,
    fields: TypedFields,
    picker: Option<Entity<ThemePicker>>,
    _following: [Subscription; 2],
}

impl SettingsView {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let connections = app.read(cx).services.connections.store().clone();
        follow_store(cx, &connections, Self::read_tabs);
        let core_versions = app.read(cx).core_versions.clone();
        observe_store(cx, &core_versions);
        cx.on_release(Self::send_what_is_left).detach();
        let core = cx.new(|cx| CoreSettings::new(app.clone(), cx));
        let following = [
            cx.observe(&app, |view, _, cx| view.read_tabs(cx)),
            cx.observe_in(&core, window, Self::follow_core),
        ];
        let mut view = Self {
            navigation: Navigation::new(app.read(cx).t(keys::SEARCH), window, cx),
            remote: cx.new(|cx| RemoteView::new(app.clone(), cx)),
            app,
            core,
            fields: TypedFields::default(),
            picker: None,
            _following: following,
        };
        view.read_tabs(cx);
        view.follow_core(view.core.clone(), window, cx);
        view
    }

    fn read_tabs(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.clone();
        self.navigation.read(app.read(cx), cx);
        if self.navigation.tab().reads_config() {
            self.core.update(cx, CoreSettings::want_config);
        }
        cx.notify();
    }

    fn follow_core(
        &mut self,
        core: Entity<CoreSettings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (typed, is_answered) = {
            let core = core.read(cx);
            (core.typed.clone(), !core.engine.loading)
        };
        self.follow_typed(&typed, is_answered, window, cx);
        cx.notify();
    }

    fn body(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match self.navigation.tab() {
            SettingsTab::General => general::general(self, cx).into_any_element(),
            SettingsTab::Appearance => appearance::appearance(self, cx).into_any_element(),
            SettingsTab::Remote => self.remote.clone().into_any_element(),
            SettingsTab::Engine => engine::engine(self, window, cx).into_any_element(),
            SettingsTab::Developer => developer::developer(self, window, cx).into_any_element(),
        }
    }

    fn columns(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let is_stacked = content_width(self.app.read(cx), window) <= STACKED_UP_TO;
        let columns = div().mt(px(BELOW_THE_TITLE)).flex();
        if is_stacked {
            let strip = navigation::strip(self, cx);
            return columns.flex_col().gap(px(STACKED_GAP)).child(strip);
        }
        let rail = navigation::rail(self, cx);
        columns
            .items_start()
            .gap(px(GAP))
            .child(div().flex_none().w(px(RAIL)).child(rail))
    }
}

impl Render for SettingsView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let title = PageHeader::new(self.app.read(cx).t(keys::TITLE));
        let body = self.body(window, cx);
        let body = div()
            .keeps_place(BODY, window, cx)
            .flex_1()
            .min_w_0()
            .child(body);
        let columns = self.columns(window, cx).child(body);
        let block = div().max_w(px(WIDEST)).mx_auto();
        page(SCREEN, &self.app, block.child(title).child(columns), cx)
    }
}
