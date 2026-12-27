use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, Context, Div, Entity, IntoElement, Render, Subscription, Window};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::channel::ChannelSelection;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::settings_dialog::{UpdateStatus, VersionPanel};
use quiver_state::arrow_details::version::switch::switch_affordance;
use quiver_state::i18n::en::arrow_page::{arrow_settings as keys, page};
use quiver_state::i18n::Translator;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{ActiveQuiver, Palette, SelectLook};

use super::row_button::RowButton;
use super::rows::{first_heading, mono_value, next_heading, value, SettingRow};
use super::{close, SETTINGS};
use crate::bridge::follow_store;
use crate::views::arrow_page::shown_arrow::ShownArrow;
use crate::views::arrow_page::versions::VersionPickers;
use crate::views::starting::{self, AskedFrom};

const PICKERS: &str = "arrow.settings.version";
const STATUS: &str = "arrow.settings.status";
const NOTE_ABOVE: f32 = 8.0;

pub struct VersionSection {
    arrow: Entity<ShownArrow>,
    host: String,
    seen: Option<ChannelSelection>,
    picked: ChannelSelection,
    panel: VersionPanel,
    status: Option<UpdateStatus>,
    _following: Subscription,
}

impl VersionSection {
    pub fn new(
        arrow: Entity<ShownArrow>,
        host: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let services = arrow.read(cx).app().read(cx).services.clone();
        follow_store(cx, services.host.store(), Self::built_again);
        follow_store(cx, services.downloads.store(), Self::built_again);
        let following = cx.observe(&arrow, |section, _, cx| section.read_again(cx));
        let mut section = Self {
            arrow,
            host,
            seen: None,
            picked: ChannelSelection::default(),
            panel: VersionPanel::default(),
            status: None,
            _following: following,
        };
        section.read_again(cx);
        section
    }

    fn read_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let now = self.arrow.read(cx).detail().map(ChannelSelection::of);
        if now != self.seen {
            self.picked = now.clone().unwrap_or_default();
            self.seen = now;
        }
        self.built_again(cx);
    }

    fn built_again(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.panel = self.panel_of(cx);
        let arrow = self.arrow.read(cx);
        let job = arrow.job(cx);
        self.status = arrow
            .detail()
            .map(|detail| UpdateStatus::of(detail, job.as_ref()));
        cx.notify();
    }

    fn panel_of(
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

    pub fn is_changed(&self) -> bool {
        self.panel.target.is_some()
    }

    pub fn cancel(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.picked = self.seen.clone().unwrap_or_default();
        self.built_again(cx);
    }

    pub fn switch(
        &self,
        cx: &mut App,
    ) {
        let Some(to) = self.panel.target.clone() else {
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
        let from = AskedFrom::page_of_the_arrow(app.read(cx));
        starting::start_from(&app, request, from, cx);
    }

    fn updates(
        &self,
        status: &UpdateStatus,
        tr: &Translator,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let update = status.can_update.then(|| {
            RowButton::Action
                .drawn(format!("{SETTINGS}.update"), tr.t(keys::UPDATE), None)
                .on_click(cx.listener(|section, _, _, cx| section.start(Action::Update, cx)))
        });
        let told = status.text(tr);
        let reported = probe(STATUS, Kind::Other, told.clone(), true, "");
        let told = value(told, palette).relative().child(reported);
        let mut row = SettingRow::new(tr.t(keys::STATUS)).control(told);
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
                    section.built_again(cx);
                });
            }),
        };
        let versions = pickers.version().filter(|_| !self.panel.only_channels);
        let version = versions.unwrap_or_else(|| {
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
        let tr = self.arrow.read(cx).app().read(cx).translator;
        let Some(status) = &self.status else {
            return div();
        };
        self.updates(status, &tr, &palette, cx)
            .child(next_heading(tr.t(keys::VERSION), &palette))
            .child(self.following(&self.panel, &tr, &palette, cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::core_api::Method;
    use quiver_state::namespace::encode_uri_component;
    use quiver_ui::install_menu;
    use serde_json::json;

    use super::*;
    use crate::views::arrow_page::settings_dialog::testing::{dialog_of, turn_to, ALONE, APPLY};
    use crate::views::arrow_page::settings_dialog::SettingsSection;
    use crate::views::arrow_page::testing::{shown, shown_pinned, Rig};
    use crate::views::starting::testing::{press, wait_for, PicksTheLast};

    const SWITCH_GAME: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable/switch";

    fn panel_of(rig: &Rig<'_>) -> VersionPanel {
        let dialog = dialog_of(rig);
        dialog.read_with(rig.window, |dialog, cx| {
            dialog.version.read(cx).panel.clone()
        })
    }

    fn status_of(rig: &Rig<'_>) -> String {
        let dialog = dialog_of(rig);
        dialog.read_with(rig.window, |dialog, cx| {
            let status = dialog.version.read(cx).status.clone();
            status.unwrap().text(&Translator::default())
        })
    }

    #[gpui::test]
    async fn a_pin_hears_of_a_newer_version_and_a_pick_changes_nothing_in_that(
        cx: &mut TestAppContext
    ) {
        let held = json!({"selector_kind": "pin", "resolved_ref": "v1"});
        let mut rig = shown_pinned("github.com/acme/game@v1", held, cx).await;
        turn_to(&mut rig, SettingsSection::Version).await;
        assert_eq!(status_of(&rig), "v2 available");
        let version = dialog_of(&rig).read_with(rig.window, |dialog, _| dialog.version.clone());
        for channel in ["stable", "nightly"] {
            version.update(rig.window, |section, cx| {
                section.picked.select_channel(channel);
                section.built_again(cx);
            });
            rig.window.run_until_parked();
            assert!(version.read_with(rig.window, |section, _| section.is_changed()));
            assert_eq!(status_of(&rig), "v2 available", "{channel}");
        }
        let status = version.read_with(rig.window, |section, _| section.status.clone());
        assert!(!status.unwrap().can_update);
    }

    #[gpui::test]
    async fn a_host_that_cannot_switch_says_so_and_offers_it_no_more(cx: &mut TestAppContext) {
        let mut rig = shown(&ALONE, json!({}), cx).await;
        rig.core
            .route_error(Method::Post, SWITCH_GAME, 404, "404 page not found");
        rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
        turn_to(&mut rig, SettingsSection::Version).await;
        assert!(panel_of(&rig).can_pick);
        press(rig.window, "arrow.settings.version.channel");
        press(rig.window, APPLY);
        wait_for(&rig.arrow, rig.window, |arrow| {
            arrow.page().is_some_and(|page| page.notice.is_some())
        })
        .await;
        let notice = rig.arrow.read_with(rig.window, |arrow, _| {
            arrow.page().and_then(|page| page.notice.clone()).unwrap()
        });
        assert_eq!(
            notice.line,
            "Couldn't switch game: Quiver Core on this host is too old"
        );
        turn_to(&mut rig, SettingsSection::Version).await;
        let only_told = VersionPanel {
            following: "v2 · stable".into(),
            ..VersionPanel::default()
        };
        assert_eq!(panel_of(&rig), only_told);
    }

    fn own(name: &str) -> (String, String) {
        let row = format!("github.com/rabbytesoftware/{name}@stable");
        let switch = format!("/v0/arrow/{}/switch", encode_uri_component(&row));
        (row, switch)
    }

    #[gpui::test]
    async fn quiver_s_own_two_arrows_have_the_section_and_core_only_its_channels(
        cx: &mut TestAppContext
    ) {
        for (name, has_versions) in [("quiver.desktop", true), ("quiver.core", false)] {
            let (row, _) = own(name);
            let mut rig = shown_pinned(&row, json!({}), cx).await;
            turn_to(&mut rig, SettingsSection::Version).await;
            let panel = panel_of(&rig);
            assert_eq!((panel.can_pick, panel.only_channels), (true, !has_versions));
            let shown = ["channel", "version"].map(|picker| {
                let id = format!("{PICKERS}.{picker}").leak();
                rig.window.debug_bounds(id).is_some()
            });
            assert_eq!(shown, [true, has_versions], "{name}");
        }
    }

    #[gpui::test]
    async fn a_channel_of_quiver_is_asked_for_like_any_other(cx: &mut TestAppContext) {
        let (row, switch) = own("quiver.desktop");
        let mut rig = shown_pinned(&row, json!({"state": "absent"}), cx).await;
        rig.core.route_status(Method::Post, &switch, 200, None);
        rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
        turn_to(&mut rig, SettingsSection::Version).await;
        press(rig.window, "arrow.settings.version.channel");
        press(rig.window, APPLY);
        rig.core.wait_call(Method::Post, &switch).await;
        let calls = rig.core.calls();
        let asked = calls.iter().find(|call| call.path == switch).unwrap();
        assert_eq!(asked.body.as_ref().unwrap()["selector"], json!("nightly"));
    }

    #[gpui::test]
    async fn a_core_that_does_not_switch_itself_says_so_in_its_own_words(cx: &mut TestAppContext) {
        let (row, switch) = own("quiver.core");
        let mut rig = shown_pinned(&row, json!({}), cx).await;
        let words = "Quiver's channel is a setting";
        rig.core.route_error(Method::Post, &switch, 422, words);
        rig.window.update(|_, cx| install_menu(cx, PicksTheLast));
        turn_to(&mut rig, SettingsSection::Version).await;
        press(rig.window, "arrow.settings.version.channel");
        press(rig.window, APPLY);
        wait_for(&rig.arrow, rig.window, |arrow| {
            arrow.page().is_some_and(|page| page.notice.is_some())
        })
        .await;
        let line = rig.arrow.read_with(rig.window, |arrow, _| {
            let notice = arrow.page().and_then(|page| page.notice.clone());
            notice.unwrap().line
        });
        assert_eq!(line, format!("Couldn't switch quiver.core: {words}"));
    }
}
