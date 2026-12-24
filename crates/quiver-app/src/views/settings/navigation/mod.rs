#[cfg(test)]
mod tests;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, SharedString, Subscription, Window};
use quiver_state::i18n::en::settings as keys;
use quiver_state::settings::{tab_groups, tab_shown, SettingsTab, TabGroup};
use quiver_ui::{ActiveQuiver, IconName, InputEvent, InputState, NavRow, SearchInput, Tag};

use super::SettingsView;
use crate::model::{AppModel, Route};
use crate::views::caption::caption;

const SEARCH: &str = "settings.search";
const CLEAR: &str = "settings.search.clear";
const ROW_GAP: f32 = 2.0;
const BELOW_THE_SEARCH: f32 = 4.0;
const HEADING_HEIGHT: f32 = 20.0;
const HEADING_GAP: f32 = 6.0;
const ABOVE_THE_FIRST: f32 = 14.0;
const ABOVE_A_GROUP: f32 = 22.0;
const NOTHING_TEXT: f32 = 12.5;
const NOTHING_PADDING: f32 = 8.0;

pub(super) struct Navigation {
    search: Entity<InputState>,
    groups: Vec<TabGroup>,
    tab: SettingsTab,
    _typing: Subscription,
}

impl Navigation {
    pub fn new(
        hint: String,
        window: &mut Window,
        cx: &mut Context<SettingsView>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let typing = cx.subscribe(&search, |view, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                view.read_tabs(cx);
            }
        });
        Self {
            search,
            groups: Vec::new(),
            tab: SettingsTab::default(),
            _typing: typing,
        }
    }

    pub fn tab(&self) -> SettingsTab {
        self.tab
    }

    pub fn read(
        &mut self,
        app: &AppModel,
        cx: &App,
    ) {
        let words = self.search.read(cx).value();
        let connections = app.services.connections.snapshot();
        let host = connections.active().map(|host| host.name.clone());
        let chosen = match app.route() {
            Route::Settings { tab } => *tab,
            _ => self.tab,
        };
        self.tab = tab_shown(chosen, &words, &app.translator);
        self.groups = tab_groups(
            &words,
            &host.unwrap_or_default(),
            app.remote_control,
            &app.translator,
        );
    }
}

pub(super) fn rail(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> Div {
    let groups = view.navigation.groups.iter().enumerate();
    let groups = groups.map(|(index, group)| {
        let above = match index {
            0 => ABOVE_THE_FIRST,
            _ => ABOVE_A_GROUP,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .child(heading(view, group, cx).mt(px(above)).mb(px(HEADING_GAP)))
            .children(group.tabs.iter().map(|tab| row(view, *tab, cx)))
    });
    div()
        .flex()
        .flex_col()
        .child(div().mb(px(BELOW_THE_SEARCH)).child(search(view)))
        .children(groups)
        .children(nothing(view, cx))
}

pub(super) fn strip(
    view: &SettingsView,
    cx: &Context<SettingsView>,
) -> Div {
    let tabs = view.navigation.groups.iter().flat_map(|group| &group.tabs);
    let rows = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(ROW_GAP))
        .children(tabs.map(|tab| row(view, *tab, cx)));
    div()
        .flex()
        .flex_col()
        .gap(px(NOTHING_PADDING))
        .child(search(view))
        .child(rows)
        .children(nothing(view, cx))
}

fn search(view: &SettingsView) -> SearchInput {
    let words = view.navigation.search.clone();
    SearchInput::new(SEARCH, &view.navigation.search)
        .on_page()
        .on_escape(move |window, cx| {
            words.update(cx, |words, cx| words.set_value("", window, cx));
        })
        .probes(SEARCH, CLEAR)
}

fn heading(
    view: &SettingsView,
    group: &TabGroup,
    cx: &App,
) -> Div {
    let label = view.app.read(cx).t(group.group.label());
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(HEADING_GAP))
        .min_h(px(HEADING_HEIGHT))
        .child(caption(&label, cx))
        .children(
            group
                .host
                .clone()
                .map(|host| div().min_w_0().child(Tag::new(host))),
        )
}

fn row(
    view: &SettingsView,
    tab: SettingsTab,
    cx: &App,
) -> NavRow {
    let (name, icon) = face_of(tab);
    let id: SharedString = format!("settings.tab.{name}").into();
    let label = view.app.read(cx).t(tab.label());
    let app = view.app.clone();
    NavRow::new(id, icon, label, move |_, _, cx| {
        app.update(cx, |app, cx| app.replace(Route::Settings { tab }, cx));
    })
    .selected(tab == view.navigation.tab)
}

fn face_of(tab: SettingsTab) -> (&'static str, IconName) {
    match tab {
        SettingsTab::General => ("general", IconName::Gear),
        SettingsTab::Appearance => ("appearance", IconName::PaintBrush),
        SettingsTab::Remote => ("remote", IconName::HardDrives),
        SettingsTab::Engine => ("engine", IconName::Cpu),
        SettingsTab::Developer => ("developer", IconName::Code),
    }
}

fn nothing(
    view: &SettingsView,
    cx: &App,
) -> Option<Div> {
    if !view.navigation.groups.is_empty() {
        return None;
    }
    let words = view.app.read(cx).t(keys::SEARCH_NONE);
    let line = div()
        .mt(px(ABOVE_THE_FIRST))
        .px(px(NOTHING_PADDING))
        .text_size(px(NOTHING_TEXT))
        .text_color(cx.quiver().palette.muted_foreground)
        .child(words);
    Some(line)
}
