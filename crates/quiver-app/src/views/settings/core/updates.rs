use gpui::Context;
use quiver_state::domain::{ArrowDetail, ArrowEntry, ConnectionStatus};
use quiver_state::extensions::version_shown;
use quiver_state::i18n::en::{screens, settings as keys};
use quiver_state::i18n::{Params, Translator};
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::queries::mutations::{Mutations, RecheckResult};
use quiver_state::settings::{NothingNew, QuiverPart, Release, UpdateStep};
use quiver_state::Result;
use quiver_ui::ToastKind;

use super::CoreSettings;
use crate::demo::settings::{read_own, CoreAnswer};

impl CoreSettings {
    pub(super) fn read_parts(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let entries = self.app.read(cx).services.arrows.entries();
        let followed = self.core_row();
        for part in QuiverPart::ALL {
            let entry = version_shown(&entries, part.namespace())
                .filter(|_| part.is_updated_by(&self.host))
                .cloned();
            if self.updates.show(part, entry).is_some() {
                self.read_detail(part, cx);
            }
        }
        self.read_runs(cx);
        if followed.is_some() && followed != self.core_row() {
            self.read_the_config_again(cx);
        }
        cx.notify();
    }

    fn core_row(&self) -> Option<String> {
        let entry = &self.updates.card(QuiverPart::Core).entry;
        entry.as_ref().map(|entry| entry.namespace.clone())
    }

    pub(super) fn read_again_once_core_is_back(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).services.status.status() != ConnectionStatus::Ready {
            return;
        }
        for part in QuiverPart::ALL {
            self.read_detail(part, cx);
        }
        self.read_what_is_missing(cx);
    }

    pub(super) fn read_detail(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        let card = self.updates.card_mut(part);
        let Some(entry) = &card.entry else {
            return self.tell_nothing_found(part, cx);
        };
        let entry = entry.clone();
        let number = card.reads.begin();
        if let Some(detail) = self.of_the_demo(&entry, cx) {
            let ahead = detail.available.clone().map(Release::from);
            self.row_answered(part, number, Ok(detail), cx);
            return self.updates.card_mut(part).checked(ahead);
        }
        let api = self.app.read(cx).services.api.clone();
        self.ask(
            async move { fetch_arrow_detail(api.as_ref(), &entry.namespace).await },
            move |settings, detail, cx| settings.row_answered(part, number, detail, cx),
            cx,
        );
    }

    fn of_the_demo(
        &self,
        entry: &ArrowEntry,
        cx: &Context<Self>,
    ) -> Option<ArrowDetail> {
        if !self.app.read(cx).demo {
            return None;
        }
        read_own(entry, CoreAnswer::from_environment())
    }

    pub(super) fn row_answered(
        &mut self,
        part: QuiverPart,
        number: u64,
        detail: Result<ArrowDetail>,
        cx: &mut Context<Self>,
    ) {
        let card = self.updates.card_mut(part);
        if !card.reads.is_newest(number) {
            return;
        }
        if let Err(error) = &detail {
            log::warn!("a part of Quiver could not be read: {error}");
        }
        card.read(number, detail.ok());
        self.read_runs(cx);
        self.tell_nothing_found(part, cx);
    }

    fn tell_nothing_found(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        if self.updates.card(part).has_found_nothing() {
            self.checked(part, None, cx);
        }
    }

    pub fn take(
        &mut self,
        step: UpdateStep,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        match step {
            UpdateStep::Check => self.check(part, cx),
            UpdateStep::Update => self.update_part(part, cx),
        }
    }

    fn check(
        &mut self,
        part: QuiverPart,
        cx: &mut Context<Self>,
    ) {
        self.updates.begin_check(part);
        let services = &self.app.read(cx).services;
        let mutations = Mutations::new(services.api.clone(), services.queries.clone());
        self.press(
            keys::ENGINE_SELF_UPDATE_NOT_CHECKED,
            async move { mutations.recheck_arrow(part.namespace()).await },
            move |settings, found, cx| settings.check_answered(part, found, cx),
            cx,
        );
        cx.notify();
    }

    fn check_answered(
        &mut self,
        part: QuiverPart,
        found: Option<RecheckResult>,
        cx: &mut Context<Self>,
    ) {
        let Some(found) = found else {
            return self.updates.card_mut(part).check_failed();
        };
        let ahead = found.available.map(Release::from);
        let ahead = ahead.filter(|release| !release.name.is_empty());
        if ahead.is_some() {
            return self.checked(part, ahead, cx);
        }
        self.updates.card_mut(part).found_nothing();
        self.read_detail(part, cx);
    }

    pub fn checked(
        &mut self,
        part: QuiverPart,
        found: Option<Release>,
        cx: &mut Context<Self>,
    ) {
        self.updates.card_mut(part).checked(found);
        cx.notify();
        let Some(nothing_new) = self.updates.nothing_new() else {
            return;
        };
        self.app.update(cx, |app, cx| {
            let words = words_of(nothing_new, &app.translator);
            app.show_toast(ToastKind::Success, words, cx);
        });
    }
}

fn words_of(
    nothing_new: NothingNew,
    translator: &Translator,
) -> String {
    let part = match nothing_new {
        NothingNew::InQuiver => return translator.t(keys::ENGINE_SELF_UPDATE_NOTHING_NEW),
        NothingNew::InPart(QuiverPart::Desktop) => screens::SETTINGS_ABOUT_APP,
        NothingNew::InPart(QuiverPart::Core) => screens::SETTINGS_ABOUT_CORE,
    };
    let part = Params::new().with("part", translator.t(part).as_str());
    translator.t_with(keys::ENGINE_SELF_UPDATE_PART_CURRENT, &part)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::core_api::Method;
    use quiver_state::persistence::ArrowCatalogRecord;

    use super::*;
    use crate::demo::settings::config;
    use crate::views::refused::testing::Refusals;
    use crate::views::settings::core::testing::{
        check_of, core_settings, know, nightly, stable, with_two_versions,
    };
    use crate::views::settings::testing::envelope;
    use crate::views::starting::testing::wait_for;

    const CORE: QuiverPart = QuiverPart::Core;

    #[gpui::test]
    async fn each_part_is_checked_on_its_own(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        let settings = core_settings(app, cx);
        settings.update(cx, |settings, cx| {
            settings.take(UpdateStep::Check, QuiverPart::Desktop, cx);
        });
        core.wait_call(Method::Patch, &check_of(QuiverPart::Desktop))
            .await;
        assert_eq!(core.calls_to(Method::Patch, &check_of(CORE)), 0);
        settings.read_with(cx, |settings, _| {
            assert!(!settings.updates.card(CORE).is_check_sent);
        });
    }

    #[gpui::test]
    async fn the_config_is_read_again_once_core_follows_another_channel(cx: &mut TestAppContext) {
        const CONFIG: &str = "/v0/config";
        let (app, core) = with_two_versions(cx).await;
        core.route(Method::Get, CONFIG, envelope(&config()));
        know(&core, &nightly());
        app.update(cx, |app, _| app.demo = false);
        let settings = core_settings(app.clone(), cx);
        settings.update(cx, |settings, cx| settings.want_config(cx));
        wait_for(&settings, cx, |settings| settings.model.is_some()).await;
        assert_eq!(core.calls_to(Method::Get, CONFIG), 1);
        app.read_with(cx, |app, _| {
            let arrows = &app.services.arrows;
            arrows.follow_replacement(&stable(), &nightly());
            arrows.show_rows(&[ArrowCatalogRecord {
                namespace: nightly(),
                ..ArrowCatalogRecord::default()
            }]);
        });
        wait_for(&settings, cx, |_| core.calls_to(Method::Get, CONFIG) == 2).await;
        let row = settings.read_with(cx, |settings, _| settings.core_row());
        assert_eq!(row, Some(nightly()));
    }

    #[gpui::test]
    async fn only_checks_that_found_nothing_new_are_told_in_a_toast(cx: &mut TestAppContext) {
        let (app, _core) = with_two_versions(cx).await;
        let settings = core_settings(app.clone(), cx);
        for (parts, found, told) in [
            (vec![CORE], Some(Release::named("v99")), None),
            (vec![CORE], None, Some("Quiver Core is up to date")),
            (QuiverPart::ALL.to_vec(), None, Some("Quiver is up to date")),
        ] {
            settings.update(cx, |settings, cx| {
                for part in &parts {
                    settings.updates.begin_check(*part);
                }
                for part in &parts {
                    settings.checked(*part, found.clone(), cx);
                }
            });
            let toast = told.map(|words| (ToastKind::Success, words.into()));
            assert_eq!(app.read_with(cx, |model, _| model.toast()), toast);
        }
    }

    #[gpui::test]
    async fn a_check_that_is_refused_is_told_once_for_both_parts(cx: &mut TestAppContext) {
        let (app, core) = with_two_versions(cx).await;
        for part in QuiverPart::ALL {
            core.route_error(Method::Patch, &check_of(part), 422, "too many requests");
        }
        let settings = core_settings(app.clone(), cx);
        let mut refusals = Refusals::of(&app, cx);
        settings.update(refusals.window, |settings, cx| {
            for part in QuiverPart::ALL {
                settings.take(UpdateStep::Check, part, cx);
            }
        });
        let has_ended = |settings: &CoreSettings| {
            let is_over = |part| settings.updates.card(part).has_check_failed;
            QuiverPart::ALL.into_iter().all(is_over)
        };
        wait_for(&settings, refusals.window, has_ended).await;
        refusals
            .is_told_alone("Couldn't check for updates", "Too many requests.")
            .await;
        let rows = settings.read_with(refusals.window, |settings, _| {
            settings.updates.card(CORE).rows().unwrap()
        });
        assert_eq!((rows.problem, rows.can_check), (None, true));
    }
}
