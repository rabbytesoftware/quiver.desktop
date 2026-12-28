use std::future::Future;
use std::time::Duration;

use gpui::{App, Entity, Task, Window};
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::removal::Removal;
use quiver_state::arrow_details::tries::Tried;
use quiver_state::domain::ArrowDetail;
use quiver_state::i18n::en::arrow_page::page;
use quiver_state::i18n::en::{arrowapp, library};
use quiver_state::i18n::{Params, Translator};
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::refused::RefusedPress;
use quiver_state::sidebar::{ArrowNow, MenuCommand, MenuLine};
use quiver_ui::MenuPlace;

use super::show;
use crate::demo;
use crate::model::{AppModel, ArrowDialog};
use crate::views::starting::{self, AskedFrom};

const LONGEST_WAIT: Duration = Duration::from_secs(2);

pub struct ArrowAsked {
    app: Entity<AppModel>,
    host: String,
    arrow: String,
    place: MenuPlace,
}

impl ArrowAsked {
    pub fn new(
        app: &Entity<AppModel>,
        host: &str,
        arrow: &str,
    ) -> Self {
        Self {
            app: app.clone(),
            host: host.to_owned(),
            arrow: arrow.to_owned(),
            place: MenuPlace::default(),
        }
    }

    pub fn at(
        mut self,
        place: MenuPlace,
    ) -> Self {
        self.place = place;
        self
    }

    pub fn read_and_show(
        self,
        lines: impl FnOnce(&ArrowNow<'_>, &AppModel) -> Vec<MenuLine> + 'static,
        on_close: impl FnOnce(Option<MenuCommand>, &mut Window, &mut App) + 'static,
        window: &Window,
        cx: &App,
    ) -> Task<()> {
        let detail = self.read(cx);
        window.spawn(cx, async move |cx| {
            let detail = detail.await;
            let shown = cx.update(|window, cx| {
                self.show(detail.as_ref(), lines, on_close, window, cx);
            });
            if shown.is_err() {
                log::debug!("the window closed before the menu of its arrow opened");
            }
        })
    }

    pub fn show(
        self,
        read: Option<&ArrowDetail>,
        lines: impl FnOnce(&ArrowNow<'_>, &AppModel) -> Vec<MenuLine>,
        on_close: impl FnOnce(Option<MenuCommand>, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.is_on_its_host(cx) {
            return on_close(None, window, cx);
        }
        let lines = self.look_at(read, lines, cx);
        let model = self.app.read(cx);
        let translator = model.translator;
        let place = self.place;
        let read = read.cloned();
        let on_close = move |picked: Option<MenuCommand>, window: &mut Window, cx: &mut App| {
            let carry_out = |command| self.carry_out(command, read.as_ref(), window, cx);
            let left = picked.and_then(carry_out);
            on_close(left, window, cx);
        };
        show(place, &lines, &translator, on_close, window, cx);
    }

    pub fn read(
        &self,
        cx: &App,
    ) -> impl Future<Output = Option<ArrowDetail>> {
        let model = self.app.read(cx);
        let row = model.services.arrows.row_named(&self.arrow);
        let of_the_demo = row
            .filter(|_| model.demo)
            .map(|row| demo::arrow::detail(&row));
        let (api, arrow) = (model.services.api.clone(), self.arrow.clone());
        let reading = model.handle().spawn(async move {
            if of_the_demo.is_some() {
                return of_the_demo;
            }
            let detail = fetch_arrow_detail(api.as_ref(), &arrow);
            match tokio::time::timeout(LONGEST_WAIT, detail).await {
                Ok(Ok(detail)) => Some(detail),
                Ok(Err(error)) => {
                    let reason = error.without_what_core_said();
                    log::warn!("the menu of {arrow} has no methods: {reason}");
                    None
                }
                Err(_) => {
                    log::warn!("the menu of {arrow} has no methods: no answer in time");
                    None
                }
            }
        });
        async move { reading.await.ok().flatten() }
    }

    pub fn look_at<T>(
        &self,
        read: Option<&ArrowDetail>,
        look: impl FnOnce(&ArrowNow<'_>, &AppModel) -> T,
        cx: &App,
    ) -> T {
        let model = self.app.read(cx);
        let services = &model.services;
        let row = services.arrows.row_of_card(&self.arrow);
        let listed = row.as_ref().map_or(&self.arrow, |row| &row.namespace);
        let now = ArrowNow {
            read,
            row: row.as_ref(),
            entries: &services.arrows.entries(),
            is_leaving: services.arrows.is_being_removed(listed),
            downloads: &services.downloads.of(&self.host),
            platform: &services.host.platform().unwrap_or_default(),
        };
        look(&now, model)
    }

    pub fn is_on_its_host(
        &self,
        cx: &App,
    ) -> bool {
        self.app.read(cx).services.host.id() == self.host
    }

    fn open_dialog(
        &self,
        dialog: ArrowDialog,
        cx: &mut App,
    ) {
        self.app
            .update(cx, |app, cx| app.open_arrow(&self.arrow, Some(dialog), cx));
    }

    fn remove(
        &self,
        removal: Removal,
        asked_about: Option<&ArrowDetail>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.look_at(asked_about, |now, _| now.still_offers(removal), cx) {
            return log::info!("{} no longer allows its removal", self.arrow);
        }
        let from = AskedFrom::page_of(self.app.read(cx));
        starting::remove_from(&self.app, &self.arrow, removal, from, window, cx);
    }

    pub fn refuse_on_another_host(
        &self,
        command: &MenuCommand,
        read: Option<&ArrowDetail>,
        cx: &mut App,
    ) {
        log::warn!("{} is on {}, which is not in use", self.arrow, self.host);
        let model = self.app.read(cx);
        let known = || model.services.arrows.name_of(&self.arrow);
        let name = read.map_or_else(known, |detail| detail.name.clone());
        let title = title_when_refused(command, &name, &model.translator);
        let press = RefusedPress::on_another_host(title, &model.translator);
        self.app.update(cx, |model, cx| model.refuse(press, cx));
    }

    fn carry_out(
        &self,
        command: MenuCommand,
        read: Option<&ArrowDetail>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<MenuCommand> {
        if !self.is_on_its_host(cx) {
            self.refuse_on_another_host(&command, read, cx);
            return None;
        }
        match command {
            MenuCommand::Act(action) => {
                let name = read.map_or("", |detail| &detail.name);
                let request = StartRequest::new(&self.host, &self.arrow, action).named(name);
                starting::start(&self.app, request, cx);
            }
            MenuCommand::OpenWindow => {
                self.app
                    .update(cx, |app, cx| app.open_own_window(&self.arrow, cx));
            }
            MenuCommand::ArrowSettings => self.open_dialog(ArrowDialog::Settings, cx),
            MenuCommand::Inspect => self.open_dialog(ArrowDialog::Inspect, cx),
            MenuCommand::Remove(removal) => self.remove(removal, read, window, cx),
            left => return Some(left),
        }
        None
    }
}

fn title_when_refused(
    command: &MenuCommand,
    name: &str,
    tr: &Translator,
) -> String {
    let tried = match command {
        MenuCommand::Act(action) => Tried::Action(action.clone()),
        MenuCommand::Remove(Removal::Uninstall) => Tried::Uninstall,
        MenuCommand::Remove(Removal::RemoveFromLibrary) => Tried::RemoveFromLibrary,
        MenuCommand::OpenWindow => {
            let named = Params::new().with("name", name);
            return tr.t_with(arrowapp::WINDOW_FAILED, &named);
        }
        MenuCommand::OpenPage | MenuCommand::ArrowSettings | MenuCommand::Inspect => {
            return tr.t(page::NOT_LOADED);
        }
        _ => return tr.t(library::NOT_SAVED),
    };
    tried.failed_line(name, tr)
}

#[cfg(test)]
mod tests;
