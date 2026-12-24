use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, Context, Entity, Window};
use quiver_state::domain::QUIVER_CORE_NAMESPACE;
use quiver_state::extensions::version_shown;
use quiver_state::i18n::en::{arrow, settings as keys};
use quiver_state::i18n::Translator;
use quiver_state::settings::core_update::{CoreUpdateNote, CoreUpdateRows, CoreUpdateStep};
use quiver_ui::inspect::Kind;
use quiver_ui::{ActiveQuiver, ButtonTone, Palette};

use crate::views::settings::parts::rows::{probed, row, small_button};
use crate::views::settings::SettingsView;

const CORE: &str = "settings.core";

struct Shown {
    view: Entity<SettingsView>,
    rows: CoreUpdateRows,
    palette: Palette,
    tr: Translator,
}

impl Shown {
    fn button(
        &self,
        name: &str,
        label: String,
        is_enabled: bool,
        press: fn(&mut SettingsView, &mut Context<SettingsView>),
    ) -> AnyElement {
        let view = self.view.clone();
        small_button(
            &format!("{CORE}.{name}"),
            label,
            ButtonTone::Plain,
            is_enabled,
            move |_: &mut Window, cx: &mut App| view.update(cx, press),
        )
    }

    fn retry_button(&self) -> Option<AnyElement> {
        let press = match self.rows.retry? {
            CoreUpdateStep::Check => SettingsView::recheck,
            CoreUpdateStep::Update => SettingsView::run_update,
        };
        let label = self.tr.t(arrow::UPDATE_RETRY);
        Some(self.button("retry", label, true, press))
    }

    fn check_button(&self) -> AnyElement {
        self.button(
            "check",
            self.tr.t(keys::ENGINE_SELF_UPDATE_CHECK),
            self.rows.check_enabled,
            SettingsView::recheck,
        )
    }

    fn update_button(&self) -> Option<AnyElement> {
        let is_enabled = self.rows.update_enabled;
        let label = self.tr.t(match is_enabled {
            true => arrow::ACTION_UPDATE,
            false => arrow::ACTION_UPDATING,
        });
        let press = SettingsView::run_update;
        self.rows
            .show_update
            .then(|| self.button("update", label, is_enabled, press))
    }

    fn note(&self) -> Option<String> {
        match &self.rows.note {
            CoreUpdateNote::Failure(message) => Some(message.clone()),
            CoreUpdateNote::Restarts => Some(self.tr.t(keys::ENGINE_SELF_UPDATE_RESTARTS)),
            CoreUpdateNote::FailedRun(detail) => detail.clone(),
            CoreUpdateNote::None => None,
        }
    }

    fn version_row(
        &self,
        name: &str,
        label: String,
        version: String,
    ) -> AnyElement {
        let id = format!("{CORE}.{name}");
        let text = div()
            .text_size(px(13.))
            .text_color(self.palette.foreground)
            .child(version.clone());
        let value = probed(
            text,
            format!("{id}.value"),
            Kind::Text,
            version.into(),
            String::new(),
        );
        row(&self.palette, &id, label, None, vec![value])
    }

    fn actions_row(&self) -> AnyElement {
        let controls = [
            self.retry_button(),
            Some(self.check_button()),
            self.update_button(),
        ];
        row(
            &self.palette,
            &format!("{CORE}.actions"),
            self.tr.t(keys::ENGINE_SELF_UPDATE_CHECK),
            self.note().map(Into::into),
            controls.into_iter().flatten().collect(),
        )
    }

    fn installed_row(&self) -> AnyElement {
        let unknown = || self.tr.t(keys::ENGINE_SELF_UPDATE_UNKNOWN);
        let version = self.rows.installed.clone().unwrap_or_else(unknown);
        let label = self.tr.t(keys::ENGINE_SELF_UPDATE_INSTALLED);
        self.version_row("installed", label, version)
    }

    fn available_row(&self) -> AnyElement {
        let current = || self.tr.t(keys::ENGINE_SELF_UPDATE_CURRENT);
        let version = self.rows.available.clone().unwrap_or_else(current);
        let label = self.tr.t(keys::ENGINE_SELF_UPDATE_AVAILABLE);
        self.version_row("available", label, version)
    }
}

pub fn update_rows(
    view: &mut SettingsView,
    cx: &mut Context<SettingsView>,
) -> Vec<AnyElement> {
    let entries = view.app.read(cx).services.arrows.entries();
    let Some(found) = version_shown(&entries, QUIVER_CORE_NAMESPACE) else {
        return Vec::new();
    };
    view.read_last_run(found, cx);
    let shown = Shown {
        view: cx.entity(),
        rows: view.card(cx).rows(found),
        palette: cx.quiver().palette,
        tr: view.app.read(cx).translator,
    };
    vec![
        shown.installed_row(),
        shown.available_row(),
        shown.actions_row(),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::{Render, TestAppContext};
    use quiver_state::core_api::Method;
    use quiver_state::namespace::namespace_segment;
    use quiver_state::settings::UpdateCard;

    use super::*;
    use crate::views::settings::parts::updates::testing::{
        failure, settings, stable, update_of, with_two_versions,
    };
    use crate::views::starting::testing::press;

    const RETRY: &str = "settings-core-retry";

    struct CoreRows(Entity<SettingsView>);

    impl Render for CoreRows {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            div().children(self.0.update(cx, update_rows))
        }
    }

    #[gpui::test]
    async fn retry_repeats_what_failed(cx: &mut TestAppContext) {
        let check = format!("/v0/arrow/{}", namespace_segment(QUIVER_CORE_NAMESPACE));
        let (busy, update) = (Some(failure("busy")), update_of(&stable()));
        let check_failed = UpdateCard {
            recheck_error: busy.clone(),
            ..UpdateCard::default()
        };
        let update_failed = UpdateCard {
            update_error: busy,
            ..UpdateCard::default()
        };
        for (card, sent, other) in [
            (
                check_failed,
                (Method::Patch, &check),
                (Method::Post, &update),
            ),
            (
                update_failed,
                (Method::Post, &update),
                (Method::Patch, &check),
            ),
        ] {
            let (app, core) = with_two_versions(cx).await;
            let host = app.read_with(cx, |model, _| model.services.host.id());
            let view = settings(app, cx);
            view.update(cx, |view, _| view.core = UpdateCard { host, ..card });
            let (_, window) = cx.add_window_view(move |_, _| CoreRows(view));
            window.run_until_parked();
            press(window, RETRY);
            core.wait_call(sent.0, sent.1).await;
            assert_eq!(core.calls_to(other.0, other.1), 0);
        }
    }
}
