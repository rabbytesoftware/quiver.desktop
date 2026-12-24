mod hosts;
mod pass;
mod sections;

use gpui::prelude::*;
use gpui::{div, px, Context};
use quiver_state::core_api::CoreApiExt;
use quiver_state::dto::config::to_config_display_rows;
use quiver_state::i18n::en::search as text;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    Button, Sheet, SheetDescription, SheetFooter, SheetHeader, SheetPanel, SheetTitle,
};

use crate::bridge::spawn_action;
use crate::views::search::SearchView;

const GAP: f32 = 20.0;
const TEXT: f32 = 14.0;

impl SearchView {
    pub(in crate::views::search) fn open_inspector(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.is_inspector_open = true;
        self.running_settings = None;
        cx.notify();
        let app = self.app.read(cx);
        if app.demo {
            return;
        }
        let (api, handle) = (app.services.api.clone(), app.handle().clone());
        let read = async move { api.get_json("/v0/config").await.ok() };
        spawn_action(cx, &handle, read, |view: &mut Self, config, cx| {
            view.running_settings = config.as_ref().and_then(search_settings);
            cx.notify();
        });
    }

    fn close_inspector(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.is_inspector_open = false;
        cx.notify();
    }
}

fn search_settings(config: &serde_json::Value) -> Option<Vec<(String, String)>> {
    let section = config.get("running")?.get("search")?.as_object()?;
    let rows = to_config_display_rows(section).into_iter();
    Some(rows.map(|row| (row.key, row.value)).collect())
}

pub(in crate::views::search) fn inspector(
    view: &SearchView,
    cx: &mut Context<SearchView>,
) -> Option<impl IntoElement> {
    if !view.is_inspector_open {
        return None;
    }
    let translator = view.app.read(cx).translator;
    let state = view.session.store.snapshot();
    let close = cx.listener(|view, _, _, cx| view.close_inspector(cx));
    let dismissed = cx.entity();
    let sections = div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .text_size(px(TEXT))
        .child(pass::pass(&view.path.words, &state, &translator, cx))
        .child(hosts::hosts(state.summary.as_ref(), &translator, cx))
        .child(sections::settings(
            view.running_settings.as_deref(),
            &translator,
            cx,
        ));
    let header = SheetHeader::new()
        .child(SheetTitle::new().child(translator.t(text::INSPECTOR_TITLE)))
        .child(SheetDescription::new().child(translator.t(text::INSPECTOR_DESCRIPTION)));
    let footer = Button::new("search.inspector.close")
        .label(translator.t(text::INSPECTOR_CLOSE))
        .on_click(close);
    let sheet = Sheet::new("search-inspector")
        .open(true)
        .on_dismiss(move |_, cx| dismissed.update(cx, |view, cx| view.close_inspector(cx)))
        .child(header)
        .child(SheetPanel::new().child(sections))
        .child(SheetFooter::new().child(footer))
        .child(probe(
            "search.inspector",
            Kind::Dialog,
            translator.t(text::INSPECTOR_TITLE),
            true,
            "",
        ));
    Some(sheet)
}
