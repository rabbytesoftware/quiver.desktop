mod search;

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, Context, Div, Entity, FontWeight, KeyDownEvent, SharedString, Subscription, Window,
};
use quiver_state::arrow_details::page::ExtensionShelf;
use quiver_theme::FontFamily;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{
    ActiveQuiver, IconName, InputEvent, InputState, SearchInput, TabItem, Tabs, TrackedText,
    WordButton,
};

use super::shown_arrow::ShownArrow;
use crate::bridge::follow_store;
use crate::model::AppModel;
use crate::views::listing::follow_listing;
use crate::views::search::session::SearchSession;
use crate::views::tiles::Cards;

const ID: &str = "arrow.extensions";
const FIELD: &str = "arrow.extensions.search";
const CLEAR: &str = "arrow.extensions.clear";
const NOTHING: &str = "arrow.extensions.none";
const OPEN_IN_SEARCH: &str = "arrow.extensions.open-in-search";
const COLUMNS: usize = 3;
const ABOVE: f32 = 30.0;
const HEADER: f32 = 34.0;
const HEADER_GAP: f32 = 20.0;
const HEADER_BELOW: f32 = 16.0;
const TITLE: f32 = 20.0;
const TITLE_LINE: f32 = 1.2 * TITLE;
const TITLE_TRACKING: f32 = -0.03 * TITLE;
const FIELD_WIDTH: f32 = 320.0;
const NOTHING_ABOVE: f32 = 22.0;
const NOTHING_TEXT: f32 = 13.0;
const LINK_ABOVE: f32 = 14.0;
const LINK_TEXT: f32 = 12.5;

pub(super) struct Extensions {
    app: Entity<AppModel>,
    arrow: Entity<ShownArrow>,
    field: Entity<InputState>,
    words: String,
    kind: Option<String>,
    session: SearchSession,
    host: String,
    shelf: Rc<ExtensionShelf>,
    _following: [Subscription; 2],
}

impl Extensions {
    pub fn new(
        app: Entity<AppModel>,
        arrow: Entity<ShownArrow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let model = app.read(cx);
        let services = model.services.clone();
        let session = SearchSession::new(&services, model.handle().clone());
        follow_store(cx, session.store.store(), Self::refresh);
        follow_store(cx, services.arrows.store(), Self::refresh);
        follow_store(cx, services.host.store(), Self::follow_the_host);
        follow_listing(cx, &app, Self::refresh);
        let field = cx.new(|cx| InputState::new(window, cx));
        let following = [
            cx.observe(&arrow, |section, _, cx| section.follow_the_arrow(cx)),
            cx.subscribe_in(&field, window, Self::typed),
        ];
        let mut section = Self {
            app,
            arrow,
            field,
            words: String::new(),
            kind: None,
            session,
            host: services.host.id(),
            shelf: Rc::default(),
            _following: following,
        };
        section.refresh(cx);
        section
    }

    fn typed(
        &mut self,
        field: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let words = field.read(cx).value().trim().to_owned();
                self.look_for(words, cx);
            }
            InputEvent::PressEnter { .. } if self.words.is_empty() => {}
            InputEvent::PressEnter { .. } => self.open_in_search(cx),
            InputEvent::Focus | InputEvent::Blur => {}
        }
    }

    fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event.keystroke.key.as_str() {
            "enter" => cx.stop_propagation(),
            "escape" => self.clear(window, cx),
            _ => {}
        }
    }

    fn clear(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.words.is_empty() {
            return;
        }
        cx.stop_propagation();
        self.field
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.look_for(String::new(), cx);
    }

    fn choose(
        &mut self,
        index: usize,
        cx: &mut Context<Self>,
    ) {
        self.kind = self.shelf.tabs.get(index).and_then(|tab| tab.kind.clone());
        self.refresh(cx);
    }

    fn tabs(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<Tabs> {
        if self.shelf.tabs.is_empty() {
            return None;
        }
        let section = cx.entity();
        let tabs = Tabs::new("arrow.extensions.kinds")
            .selected(self.shelf.chosen)
            .on_change(move |index, _, cx| {
                section.update(cx, |section, cx| section.choose(index, cx));
            });
        let kinds = self.shelf.tabs.iter().map(|tab| {
            let kind = tab.kind.as_deref().unwrap_or("all");
            TabItem::new(tab.label.clone())
                .count(tab.count)
                .id(format!("{ID}.kind.{kind}"))
        });
        Some(kinds.fold(tabs, Tabs::tab))
    }

    fn header(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let ink = cx.quiver().palette.foreground;
        let title = self.shelf.title.clone();
        let title = TrackedText::new(title, TITLE, TITLE_LINE, TITLE_TRACKING, ink)
            .family(FontFamily::Display.family())
            .weight(FontWeight::SEMIBOLD);
        let placeholder = SharedString::from(self.shelf.placeholder.clone());
        self.field.update(cx, |field, cx| {
            field.set_placeholder(placeholder, window, cx);
        });
        let field = SearchInput::new(ID, &self.field)
            .on_page()
            .tall()
            .probes(FIELD, CLEAR);
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .min_h(px(HEADER))
            .gap(px(HEADER_GAP))
            .mb(px(HEADER_BELOW))
            .child(title)
            .children(self.tabs(cx))
            .child(div().flex_1())
            .child(
                div()
                    .id(FIELD)
                    .debug_selector(|| FIELD.into())
                    .flex_none()
                    .w(px(FIELD_WIDTH))
                    .on_key_down(cx.listener(Self::key_down))
                    .child(field),
            )
    }

    fn cards(&self) -> Option<Cards> {
        let count = self.shelf.cards.len();
        (count > 0).then_some(Cards {
            screen: ID,
            count,
            columns: COLUMNS,
            has_heading: false,
        })
    }

    fn nothing(
        &self,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let words = self.app.read(cx).t(self.shelf.line?);
        let quiet = cx.quiver().palette.muted_foreground;
        let shown = div()
            .relative()
            .mt(px(NOTHING_ABOVE))
            .text_size(px(NOTHING_TEXT))
            .text_color(quiet)
            .child(words.clone())
            .child(probe(NOTHING, Kind::Text, words, true, ""));
        Some(shown)
    }

    fn link(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let label = self.shelf.link.clone()?;
        let ink = cx.quiver().palette.foreground;
        let open = cx.listener(|section, _, _, cx| section.open_in_search(cx));
        let link = WordButton::new(OPEN_IN_SEARCH, label, open)
            .weight(FontWeight::SEMIBOLD)
            .icon(IconName::ArrowRight)
            .text(LINK_TEXT)
            .ink(ink);
        Some(div().flex().mt(px(LINK_ABOVE)).child(link))
    }
}

impl Render for Extensions {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if !self.shelf.is_shown {
            return div();
        }
        let shelf = self.shelf.clone();
        let app = self.app.clone();
        let cards = self
            .cards()
            .map(|cards| cards.grid(&app, move |index| shelf.cards[index].clone()));
        let title = self.shelf.title.clone();
        div()
            .relative()
            .mt(px(ABOVE))
            .child(self.header(window, cx))
            .children(cards)
            .children(self.nothing(cx))
            .children(self.link(cx))
            .child(probe(ID, Kind::Other, title, true, ""))
    }
}

#[cfg(test)]
mod tests;
