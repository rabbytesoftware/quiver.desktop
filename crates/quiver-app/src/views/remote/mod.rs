mod adding;
mod connection_row;
mod host_commands;
mod labelled;
mod plain_button;
mod removing;
mod renaming;
#[cfg(test)]
pub(crate) mod testing;
#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Entity, Render, Window};
use quiver_state::i18n::en::remote as keys;
use quiver_state::remote::{host_rows, HostRow};
use quiver_state::settings::RemoteControl;
use quiver_ui::IconName;

use crate::bridge::follow_store;
use crate::model::AppModel;
use crate::views::settings::rows::{action_button, switch, SettingRow, SettingSection};

pub use adding::open_adding;

const CONTROL: &str = "remote.control";
const ADD: &str = "remote.add";
const ABOVE_THE_ROWS: f32 = 4.0;
const ABOVE_THE_BUTTON: f32 = 16.0;

pub struct RemoteView {
    app: Entity<AppModel>,
    hosts: Vec<HostRow>,
}

impl RemoteView {
    pub fn new(
        app: Entity<AppModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        let model = app.read(cx);
        let (services, crossing) = (model.services.clone(), model.crossing.clone());
        follow_store(cx, services.connections.store(), Self::read_hosts);
        follow_store(cx, services.status.store(), Self::read_hosts);
        follow_store(cx, &crossing, Self::read_hosts);
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        let mut view = Self {
            app,
            hosts: Vec::new(),
        };
        view.read_hosts(cx);
        view
    }

    fn read_hosts(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let model = self.app.read(cx);
        let services = &model.services;
        self.hosts = host_rows(
            &services.connections.snapshot(),
            &model.crossing.snapshot(),
            services.status.status(),
            services.status.problem().as_ref(),
        );
        cx.notify();
    }

    fn control(
        &self,
        cx: &App,
    ) -> SettingSection {
        let model = self.app.read(cx);
        let title = model.t(keys::TITLE);
        let app = self.app.clone();
        let change = move |is_on, cx: &mut App| {
            let remote_control = RemoteControl::from_stored(Some(is_on));
            app.update(cx, |app, cx| app.turn_remote_control(remote_control, cx));
        };
        let is_on = model.remote_control.is_on();
        let row = SettingRow::new(CONTROL, title.clone())
            .described(model.t(keys::DESCRIPTION))
            .child(switch(CONTROL, title.clone(), is_on, change));
        SettingSection::new(title).child(row)
    }

    fn connections(
        &self,
        cx: &Context<Self>,
    ) -> Option<SettingSection> {
        let model = self.app.read(cx);
        if !model.remote_control.is_on() {
            return None;
        }
        let rows = self.hosts.iter().map(|host| self.connection_row(host, cx));
        let app = self.app.clone();
        let open = move |window: &mut Window, cx: &mut App| open_adding(&app, window, cx);
        let add = action_button(ADD, IconName::Plus, model.t(keys::ADD_BUTTON), true, open);
        let add = div().mt(px(ABOVE_THE_BUTTON)).flex().child(add);
        let section = SettingSection::new(model.t(keys::CONNECTIONS));
        let rows = div().mt(px(ABOVE_THE_ROWS)).children(rows);
        Some(section.child(rows).child(add))
    }
}

impl Render for RemoteView {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().child(self.control(cx)).children(self.connections(cx))
    }
}
