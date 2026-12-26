mod groups;
mod manifest;
mod tab;

use gpui::prelude::*;
use gpui::{
    div, px, App, Context, Div, Entity, Hsla, IntoElement, Render, SharedString, Subscription,
    Window,
};
use quiver_state::arrow_details::inspect::Inspected;
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    ActiveQuiver, Dialog, LargeCard, Palette, ScrollArea, Select, SelectLook, SelectOption,
    TabItem, Tabs, TabsLook,
};
use std::rc::Rc;

use self::manifest::ManifestText;
use self::tab::Tab;
use super::dialog_header::dialog_header;
use super::shown_arrow::ShownArrow;
use crate::bridge::follow_store;
use crate::model::AppModel;

pub const INSPECT: &str = "arrow.inspect";
const TABS: &str = "arrow.inspect.tabs";
const BODY: &str = "arrow.inspect.body";
const CLOSE: &str = "arrow.inspect.close";
const WIDTH: f32 = 700.0;
const ART_WIDTH: f32 = 300.0;
const HEIGHT: f32 = 700.0;
const TABS_PADDING: f32 = 26.0;
const SELECT_ABOVE: f32 = 6.0;
const BODY_PADDING_X: f32 = 26.0;
const BODY_ABOVE: f32 = 22.0;
const BODY_BELOW: f32 = 26.0;

pub struct InspectDialog {
    arrow: Entity<ShownArrow>,
    tab: Tab,
    platform: Option<String>,
    manifest: Option<Entity<ManifestText>>,
    inspected: Option<Rc<Inspected>>,
    _following: [Subscription; 2],
}

pub fn open(
    arrow: &Entity<ShownArrow>,
    cx: &mut App,
) {
    let app = arrow.read(cx).app().clone();
    let dialog = cx.new(|cx| InspectDialog::new(arrow.clone(), cx));
    app.update(cx, |model, cx| {
        model.open_modal_of_this_host(INSPECT, dialog.into(), cx)
    });
}

fn close(
    app: &Entity<AppModel>,
    cx: &mut App,
) {
    app.update(cx, |model, cx| model.close_modal(INSPECT, cx));
}

impl InspectDialog {
    fn new(
        arrow: Entity<ShownArrow>,
        cx: &mut Context<Self>,
    ) -> Self {
        let host = arrow.read(cx).app().read(cx).services.host.clone();
        follow_store(cx, host.store(), Self::read_again);
        let banner = arrow.read(cx).banner().clone();
        let following = [
            cx.observe(&arrow, |dialog, _, cx| dialog.follow_the_arrow(cx)),
            cx.observe(&banner, |_, _, cx| cx.notify()),
        ];
        let mut dialog = Self {
            arrow,
            tab: Tab::WhatItDoes,
            platform: None,
            manifest: None,
            inspected: None,
            _following: following,
        };
        dialog.read_again(cx);
        dialog
    }

    fn follow_the_arrow(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let arrow = self.arrow.read(cx);
        if arrow.detail().is_none() {
            return close(&arrow.app().clone(), cx);
        }
        self.read_again(cx);
    }

    fn read_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.inspected = self.inspect(cx).map(Rc::new);
        cx.notify();
    }

    fn turn_to(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = Tab::ALL.get(index) else {
            return;
        };
        self.tab = *tab;
        if self.tab == Tab::Manifest && self.manifest.is_none() {
            let arrow = self.arrow.clone();
            self.manifest = Some(cx.new(|cx| ManifestText::new(&arrow, cx)));
        }
        cx.notify();
    }

    fn inspect(
        &self,
        cx: &App,
    ) -> Option<Inspected> {
        let arrow = self.arrow.read(cx);
        let model = arrow.app().read(cx);
        let platform = model.services.host.platform().unwrap_or_default();
        let picked = self.platform.as_deref();
        let detail = arrow.detail()?;
        Some(Inspected::of(detail, &platform, picked, &model.translator))
    }

    fn tabs(
        &self,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let shown = Tab::ALL.iter().position(|tab| *tab == self.tab);
        let tabs = Tab::ALL.iter().fold(Tabs::new(TABS), |tabs, tab| {
            tabs.tab(TabItem::new(tab.label(tr)).id(tab.id()))
        });
        let tabs = tabs
            .selected(shown.unwrap_or_default())
            .look(TabsLook::Dialog)
            .on_change(cx.processor(|dialog, index, _, cx| dialog.turn_to(index, cx)));
        div()
            .debug_selector(|| TABS.into())
            .flex_none()
            .px(px(TABS_PADDING))
            .border_b_1()
            .border_color(palette.line)
            .child(tabs)
    }

    fn platforms(
        &self,
        inspected: &Inspected,
        ink: Hsla,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        const ID: &str = "arrow.inspect.platform";
        if inspected.choices.len() < 2 {
            return None;
        }
        let options = inspected
            .choices
            .iter()
            .map(|choice| SelectOption::new(choice.platform.clone(), choice.label.clone()))
            .collect();
        let shown = inspected.platform.clone();
        let reported = format!("value={shown}");
        let select = Select::new(ID)
            .look(SelectLook::Art(ink))
            .options(options)
            .value(Some(shown.into()))
            .on_change(cx.processor(|dialog, value: SharedString, _, cx| {
                dialog.platform = Some(value.to_string());
                dialog.read_again(cx);
            }));
        let probed = probe(ID, Kind::Select, "platform", true, reported);
        Some(
            div()
                .relative()
                .mt(px(SELECT_ABOVE))
                .child(select)
                .child(probed),
        )
    }

    fn body(
        &self,
        inspected: &Inspected,
        palette: &Palette,
        tr: &Translator,
    ) -> Div {
        let body = div().flex_1().min_h_0();
        match (&self.manifest, self.tab) {
            (Some(manifest), Tab::Manifest) => body.child(manifest.clone()),
            _ => {
                let groups = groups::what_it_does(inspected, tr, palette)
                    .px(px(BODY_PADDING_X))
                    .pt(px(BODY_ABOVE))
                    .pb(px(BODY_BELOW));
                body.child(ScrollArea::new(BODY).child(groups))
            }
        }
    }
}

impl Render for InspectDialog {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let app = self.arrow.read(cx).app().clone();
        let tr = app.read(cx).translator;
        let Some(inspected) = self.inspected.clone() else {
            return Dialog::new(INSPECT);
        };
        let banner = self.arrow.read(cx).banner().read(cx);
        let ink = LargeCard::ink(banner.surface().as_ref());
        let platforms = self.platforms(&inspected, ink, cx);
        let header = dialog_header(CLOSE, ART_WIDTH, &self.arrow, close, cx)
            .map(|header| header.children(platforms));
        Dialog::new(INSPECT)
            .open(true)
            .at_once()
            .width(WIDTH)
            .h(px(HEIGHT))
            .show_close(false)
            .on_dismiss(move |_, cx| close(&app, cx))
            .children(header)
            .child(self.tabs(&tr, &palette, cx))
            .child(self.body(&inspected, &palette, &tr))
            .child(probe(INSPECT, Kind::Dialog, "inspect", true, ""))
    }
}

#[cfg(test)]
mod tests;
