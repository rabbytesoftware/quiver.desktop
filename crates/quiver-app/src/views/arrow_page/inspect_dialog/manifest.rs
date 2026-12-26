use gpui::prelude::*;
use gpui::{
    div, list, px, AnyElement, Context, Entity, IntoElement, ListAlignment, ListState, Render,
    SharedString, Window,
};
use quiver_state::arrow_details::reading::fetch_manifest_text;
use quiver_theme::{FontFamily, Radius};
use quiver_ui::{words, ActiveQuiver};

use crate::bridge::spawn_action;
use crate::demo::arrow as demo;
use crate::views::arrow_page::shown_arrow::ShownArrow;

const MARGIN_X: f32 = 26.0;
const MARGIN_Y: f32 = 22.0;
const PADDING: f32 = 10.0;
const TEXT: f32 = 11.5;
const LINE: f32 = 17.0;
const DRAWN_AHEAD: f32 = 200.0;

pub(super) struct ManifestText {
    lines: Vec<SharedString>,
    list: ListState,
}

fn lines_of(text: &str) -> Vec<SharedString> {
    text.lines().map(|line| line.to_string().into()).collect()
}

fn list_of(count: usize) -> ListState {
    ListState::new(count, ListAlignment::Top, px(DRAWN_AHEAD))
}

impl ManifestText {
    pub(super) fn new(
        arrow: &Entity<ShownArrow>,
        cx: &mut Context<Self>,
    ) -> Self {
        let arrow = arrow.read(cx);
        let model = arrow.app().read(cx);
        if let Some(detail) = arrow.detail().filter(|_| model.demo) {
            return Self::of(lines_of(&demo::manifest(detail)));
        }
        let (api, handle) = (model.services.api.clone(), model.handle().clone());
        let namespace = arrow.detail().map(|detail| detail.namespace.clone());
        let namespace = namespace.unwrap_or_default();
        let work = async move {
            let read = fetch_manifest_text(api.as_ref(), &namespace).await;
            lines_of(&read.unwrap_or_else(|err| err.to_string()))
        };
        spawn_action(cx, &handle, work, |manifest, lines, cx| {
            *manifest = Self::of(lines);
            cx.notify();
        });
        Self::of(Vec::new())
    }

    fn of(lines: Vec<SharedString>) -> Self {
        Self {
            list: list_of(lines.len()),
            lines,
        }
    }

    #[cfg(test)]
    pub(super) fn has_lines(&self) -> bool {
        !self.lines.is_empty()
    }

    fn line(
        &mut self,
        index: usize,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> AnyElement {
        let line = self.lines.get(index).cloned().unwrap_or_default();
        div()
            .min_h(px(LINE))
            .px(px(PADDING))
            .child(words(line))
            .into_any_element()
    }
}

impl Render for ManifestText {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let lines = list(self.list.clone(), cx.processor(Self::line)).size_full();
        let framed = div()
            .size_full()
            .py(px(PADDING))
            .border_1()
            .border_color(palette.line)
            .rounded(px(Radius::CONTROL))
            .bg(palette.soft_strong)
            .font_family(FontFamily::Mono.family())
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .child(lines);
        div()
            .size_full()
            .px(px(MARGIN_X))
            .py(px(MARGIN_Y))
            .child(framed)
    }
}
