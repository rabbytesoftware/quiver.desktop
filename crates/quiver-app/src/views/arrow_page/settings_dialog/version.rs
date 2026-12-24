use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, IntoElement, Render, Subscription, Window};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::channel::ChannelSelection;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::page::ArrowPage;
use quiver_state::arrow_details::settings_dialog::{UpdateStatus, VersionPanel};
use quiver_state::arrow_details::version::switch::switch_affordance;
use quiver_state::domain::ArrowDetail;
use quiver_state::i18n::en::arrow_page::{arrow_settings as keys, page};
use quiver_state::i18n::Translator;
use quiver_ui::{ActiveQuiver, Palette, SelectLook};

use super::row_button::RowButton;
use super::rows::{first_heading, mono_value, next_heading, value, SettingRow};
use super::{close, SETTINGS};
use crate::views::arrow_page::shown_arrow::ShownArrow;
use crate::views::arrow_page::versions::VersionPickers;
use crate::views::starting;

const PICKERS: &str = "arrow.settings.version";
const NOTE_ABOVE: f32 = 8.0;

pub struct VersionSection {
    arrow: Entity<ShownArrow>,
    host: String,
    seen: Option<ChannelSelection>,
    picked: ChannelSelection,
    _following: Subscription,
}

impl VersionSection {
    pub fn new(
        arrow: Entity<ShownArrow>,
        host: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let following = cx.observe(&arrow, |section, _, cx| {
            section.read_again(cx);
            cx.notify();
        });
        let mut section = Self {
            arrow,
            host,
            seen: None,
            picked: ChannelSelection::default(),
            _following: following,
        };
        section.read_again(cx);
        section
    }

    fn read_again(
        &mut self,
        cx: &App,
    ) {
        let now = self.arrow.read(cx).detail().map(ChannelSelection::of);
        if now == self.seen {
            return;
        }
        self.picked = now.clone().unwrap_or_default();
        self.seen = now;
    }

    fn panel(
        &self,
        cx: &App,
    ) -> VersionPanel {
        let arrow = self.arrow.read(cx);
        let model = arrow.app().read(cx);
        let Some(detail) = arrow.detail() else {
            return VersionPanel::default();
        };
        let job = arrow.job(cx);
        let affordance = switch_affordance(detail, &model.services.host, job.as_ref());
        VersionPanel::of(detail, affordance, &self.picked, &model.translator)
    }

    pub fn is_changed(
        &self,
        cx: &App,
    ) -> bool {
        self.panel(cx).target.is_some()
    }

    pub fn cancel(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.picked = self.seen.clone().unwrap_or_default();
        cx.notify();
    }

    pub fn switch(
        &self,
        cx: &mut App,
    ) {
        let Some(to) = self.panel(cx).target else {
            return;
        };
        self.start(Action::Switch { to }, cx);
    }

    fn start(
        &self,
        action: Action,
        cx: &mut App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let app = arrow.app().clone();
        let request = StartRequest::new(&self.host, &detail.namespace, action);
        close(&app, cx);
        starting::start(&app, request, cx);
    }

    fn updates(
        &self,
        detail: &ArrowDetail,
        page: &ArrowPage,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let status = UpdateStatus::of(detail, &page.row);
        let update = status.can_update.then(|| {
            RowButton::Action
                .drawn(format!("{SETTINGS}.update"), tr.t(keys::UPDATE), None)
                .on_click(cx.listener(|section, _, _, cx| section.start(Action::Update, cx)))
        });
        let mut row =
            SettingRow::new(tr.t(keys::STATUS)).control(value(tr.t(status.label), palette));
        if let Some(update) = update {
            row = row.control(update);
        }
        div()
            .child(first_heading(tr.t(keys::UPDATES), palette))
            .child(row.drawn(palette))
    }

    fn pickers(
        &self,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let section = cx.entity();
        let pickers = VersionPickers {
            place: PICKERS,
            look: SelectLook::Dialog,
            picked: &self.picked,
            on_pick: Rc::new(move |picker, value, _, cx| {
                section.update(cx, |section, cx| {
                    picker.change(&mut section.picked, value);
                    cx.notify();
                });
            }),
        };
        let version = pickers.version().unwrap_or_else(|| {
            let shown = self.picked.selected_version().unwrap_or_default();
            mono_value(shown.to_string(), palette).into_any_element()
        });
        div()
            .child(
                SettingRow::new(tr.t(page::CHANNEL))
                    .control(pickers.channel(tr))
                    .drawn(palette),
            )
            .child(
                SettingRow::new(tr.t(page::VERSION))
                    .control(version)
                    .drawn(palette),
            )
    }

    fn following(
        &self,
        panel: &VersionPanel,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        if !panel.can_pick {
            return SettingRow::new(tr.t(keys::FOLLOWING))
                .control(mono_value(panel.following.clone(), palette))
                .drawn(palette);
        }
        let notes = [&panel.note, &panel.older].into_iter().flatten();
        let notes = notes.map(|note| value(note.clone(), palette).mt(px(NOTE_ABOVE)));
        self.pickers(tr, palette, cx).children(notes)
    }
}

impl Render for VersionSection {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let arrow = self.arrow.read(cx);
        let tr = arrow.app().read(cx).translator;
        let read = arrow.detail().cloned().zip(arrow.page().cloned());
        let Some((detail, page)) = read else {
            return div();
        };
        let panel = self.panel(cx);
        self.updates(&detail, &page, &tr, &palette, cx)
            .child(next_heading(tr.t(keys::VERSION), &palette))
            .child(self.following(&panel, &tr, &palette, cx))
    }
}
